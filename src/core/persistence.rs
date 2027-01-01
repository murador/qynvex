//! Tracciabilità implementazione persistenza (V0.2).
//!
//! Requisiti/sorgenti coperti:
//! - docs/releases/v0.2/design.md:
//!   - creazione durevole: create directory + LOCK + wal.tmp -> wal + sync directory.
//!   - scritture CRUD: append WAL prima dell'applicazione in memoria.
//!   - apertura e recupero: replay snapshot + WAL con verifiche CRC/LSN/formato.
//!   - checkpoint: pubblicazione snapshot e rotazione WAL con base LSN aggiornata.
//! - docs/adr/009-durabilita.md:
//!   - sync per mutazione e gestione esito incerto con CommitUncertain.
//! - docs/adr/011-lock.md:
//!   - lock esclusivo non bloccante su LOCK e DatabaseBusy su contesa.
//! - docs/adr/012-creazione-apertura.md:
//!   - separazione create/open; open non inizializza file mancanti.
//! - docs/adr/013-formato.md:
//!   - header WAL v1 + Database ID stabile + base LSN nel WAL.
//! - docs/adr/014-limiti-crc.md:
//!   - CRC32C su header/record/snapshot e controlli preventivi sui limiti.
//! - docs/adr/015-errori.md:
//!   - mappatura esplicita errori persistenza, corruzione, formato e checkpoint incerto.
//! - docs/adr/016-checkpoint.md:
//!   - snapshot.tmp -> snapshot, wal.tmp -> wal e sync directory tra i passaggi.
use std::fs::{File, OpenOptions, TryLockError, create_dir, rename};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crc32c::crc32c;
use uuid::Uuid;

use crate::{QynvexError, storage::memory::MemoryStore};

const LOCK_FILE_NAME: &str = "LOCK";
const WAL_FILE_NAME: &str = "wal";
const WAL_TMP_FILE_NAME: &str = "wal.tmp";
const SNAPSHOT_FILE_NAME: &str = "snapshot";
const SNAPSHOT_TMP_FILE_NAME: &str = "snapshot.tmp";

const WAL_MAGIC: &[u8; 4] = b"QWAL";
const SNAPSHOT_MAGIC: &[u8; 4] = b"QSNP";
const WAL_VERSION: u16 = 1;
const SNAPSHOT_VERSION: u16 = 1;

const WAL_HEADER_SIZE: usize = 34;
const WAL_RECORD_HEADER_SIZE: usize = 21;
const WAL_RECORD_FIXED_OVERHEAD: u64 = 25;

const SNAPSHOT_FIXED_SIZE_WITH_CRC: u64 = 42;
const MAX_KEY_SIZE: usize = 64 * 1024;
const MAX_VALUE_SIZE: usize = 64 * 1024 * 1024;
const MAX_WAL_SIZE: u64 = 8 * 1024 * 1024 * 1024;
const MAX_SNAPSHOT_SIZE: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(crate) enum WalOperation {
    Insert = 1,
    Update = 2,
    Delete = 3,
}

impl TryFrom<u8> for WalOperation {
    type Error = QynvexError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Insert),
            2 => Ok(Self::Update),
            3 => Ok(Self::Delete),
            _ => Err(QynvexError::UnsupportedFormat),
        }
    }
}

struct SnapshotData {
    db_id: [u8; 16],
    last_lsn: u64,
    storage: MemoryStore,
}

pub(crate) struct Persistence {
    _lock: File,
    wal_file: File,
    wal_path: PathBuf,
    db_id: [u8; 16],
    pub(crate) last_lsn: u64,
    wal_size: u64,
}

impl Persistence {
    pub(crate) fn create(path: &Path) -> Result<Self, QynvexError> {
        let parent = path.parent().ok_or(QynvexError::InvalidDatabase)?;
        if !parent.is_dir() {
            return Err(QynvexError::InvalidDatabase);
        }
        if path.exists() {
            return Err(QynvexError::DatabaseAlreadyExists);
        }

        create_dir(path)?;
        sync_directory(path)?;

        let lock_path = path.join(LOCK_FILE_NAME);
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&lock_path)?;
        try_lock_exclusive(&lock)?;
        lock.sync_all()?;

        let db_id = *Uuid::new_v4().as_bytes();
        let wal_tmp_path = path.join(WAL_TMP_FILE_NAME);
        let wal_path = path.join(WAL_FILE_NAME);
        let wal_header = encode_wal_header(&db_id, 0);

        {
            let mut wal_tmp = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&wal_tmp_path)?;
            wal_tmp.write_all(&wal_header)?;
            wal_tmp.sync_all()?;
        }

        rename(&wal_tmp_path, &wal_path)?;
        sync_directory(path)?;
        sync_directory(parent)?;

        let mut wal_file = OpenOptions::new().read(true).write(true).open(&wal_path)?;
        let wal_size = wal_file.metadata()?.len();
        wal_file.seek(SeekFrom::End(0))?;

        Ok(Self {
            _lock: lock,
            wal_file,
            wal_path,
            db_id,
            last_lsn: 0,
            wal_size,
        })
    }

    pub(crate) fn open(path: &Path) -> Result<(Self, MemoryStore), QynvexError> {
        if !path.is_dir() {
            return Err(QynvexError::InvalidDatabase);
        }

        let lock_path = path.join(LOCK_FILE_NAME);
        let lock = OpenOptions::new().read(true).write(true).open(&lock_path)?;
        try_lock_exclusive(&lock)?;

        let snapshot = load_snapshot_if_present(path)?;
        let wal_path = path.join(WAL_FILE_NAME);
        let mut wal_file = OpenOptions::new().read(true).write(true).open(&wal_path)?;
        let (base_lsn, wal_db_id) = decode_wal_header(&wal_file)?;

        let (db_id, snapshot_lsn, mut storage) = if let Some(snapshot_data) = snapshot {
            if snapshot_data.db_id != wal_db_id {
                return Err(QynvexError::CorruptedData);
            }
            if base_lsn > snapshot_data.last_lsn {
                return Err(QynvexError::CorruptedData);
            }
            (
                snapshot_data.db_id,
                snapshot_data.last_lsn,
                snapshot_data.storage,
            )
        } else {
            if base_lsn != 0 {
                return Err(QynvexError::CorruptedData);
            }
            (wal_db_id, 0, MemoryStore::default())
        };

        let replay = replay_wal(&wal_file, &mut storage, base_lsn, snapshot_lsn)?;
        if let Some(valid_size) = replay.truncate_to {
            wal_file.set_len(valid_size)?;
            wal_file.sync_all()?;
            sync_directory(path)?;
        }

        wal_file.seek(SeekFrom::End(0))?;
        let wal_size = wal_file.metadata()?.len();

        Ok((
            Self {
                _lock: lock,
                wal_file,
                wal_path,
                db_id,
                last_lsn: replay.last_lsn,
                wal_size,
            },
            storage,
        ))
    }

    pub(crate) fn append(
        &mut self,
        operation: WalOperation,
        key: &str,
        value: &[u8],
    ) -> Result<u64, QynvexError> {
        validate_record_sizes(key.as_bytes(), value)?;

        let next_lsn = self
            .last_lsn
            .checked_add(1)
            .ok_or(QynvexError::LsnExhausted)?;
        let record = encode_record(next_lsn, operation, key.as_bytes(), value)?;

        let next_size = self
            .wal_size
            .checked_add(record.len() as u64)
            .ok_or(QynvexError::LimitExceeded)?;
        if next_size > MAX_WAL_SIZE {
            return Err(QynvexError::CheckpointRequired);
        }

        self.wal_file
            .write_all(&record)
            .and_then(|_| self.wal_file.sync_all())
            .map_err(|source| QynvexError::CommitUncertain {
                lsn: next_lsn,
                source,
            })?;

        self.last_lsn = next_lsn;
        self.wal_size = next_size;
        Ok(next_lsn)
    }

    pub(crate) fn checkpoint(
        &mut self,
        sorted_entries: &[(String, Vec<u8>)],
    ) -> Result<(), QynvexError> {
        let db_dir = self.wal_path.parent().ok_or(QynvexError::InvalidDatabase)?;
        let snapshot_tmp_path = db_dir.join(SNAPSHOT_TMP_FILE_NAME);
        let snapshot_path = db_dir.join(SNAPSHOT_FILE_NAME);
        let wal_tmp_path = db_dir.join(WAL_TMP_FILE_NAME);

        let snapshot_bytes = encode_snapshot(self.db_id, self.last_lsn, sorted_entries)?;
        let wal_header = encode_wal_header(&self.db_id, self.last_lsn);

        let write_snapshot = || -> std::io::Result<()> {
            let mut snapshot_tmp = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&snapshot_tmp_path)?;
            snapshot_tmp.write_all(&snapshot_bytes)?;
            snapshot_tmp.sync_all()?;
            rename(&snapshot_tmp_path, &snapshot_path)?;
            sync_directory(db_dir).map_err(to_io_error)?;
            Ok(())
        };

        write_snapshot().map_err(|source| QynvexError::CheckpointUncertain { source })?;

        let write_wal = || -> std::io::Result<()> {
            let mut wal_tmp = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&wal_tmp_path)?;
            wal_tmp.write_all(&wal_header)?;
            wal_tmp.sync_all()?;
            rename(&wal_tmp_path, &self.wal_path)?;
            sync_directory(db_dir).map_err(to_io_error)?;
            Ok(())
        };

        write_wal().map_err(|source| QynvexError::CheckpointUncertain { source })?;

        self.wal_file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.wal_path)
            .map_err(|source| QynvexError::CheckpointUncertain { source })?;
        self.wal_file
            .seek(SeekFrom::End(0))
            .map_err(|source| QynvexError::CheckpointUncertain { source })?;
        self.wal_size = self
            .wal_file
            .metadata()
            .map_err(|source| QynvexError::CheckpointUncertain { source })?
            .len();

        Ok(())
    }
}

struct ReplayResult {
    last_lsn: u64,
    truncate_to: Option<u64>,
}

fn replay_wal(
    wal_file: &File,
    storage: &mut MemoryStore,
    base_lsn: u64,
    snapshot_lsn: u64,
) -> Result<ReplayResult, QynvexError> {
    let mut file = wal_file.try_clone()?;
    file.seek(SeekFrom::Start(WAL_HEADER_SIZE as u64))?;

    let mut expected_lsn = base_lsn;
    let mut valid_end = WAL_HEADER_SIZE as u64;

    loop {
        let (record_header, partial_header) = read_record_header_or_eof(&mut file)?;
        let Some(record_header) = record_header else {
            if expected_lsn < snapshot_lsn {
                return Err(QynvexError::CorruptedData);
            }
            return Ok(ReplayResult {
                last_lsn: expected_lsn,
                truncate_to: partial_header.then_some(valid_end),
            });
        };

        let header_crc_expected = u32::from_le_bytes(record_header[17..21].try_into().unwrap());
        let header_crc_computed = crc32c(&record_header[..17]);
        if header_crc_expected != header_crc_computed {
            return Err(QynvexError::CorruptedData);
        }

        let lsn = u64::from_le_bytes(record_header[0..8].try_into().unwrap());
        let operation = WalOperation::try_from(record_header[8])?;
        let key_len = u32::from_le_bytes(record_header[9..13].try_into().unwrap()) as usize;
        let value_len = u32::from_le_bytes(record_header[13..17].try_into().unwrap()) as usize;
        validate_lengths(key_len, value_len)?;

        let payload_size = key_len
            .checked_add(value_len)
            .and_then(|size| size.checked_add(4))
            .ok_or(QynvexError::LimitExceeded)?;
        let mut payload = vec![0u8; payload_size];
        match file.read_exact(&mut payload) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
                if expected_lsn < snapshot_lsn {
                    return Err(QynvexError::CorruptedData);
                }
                return Ok(ReplayResult {
                    last_lsn: expected_lsn,
                    truncate_to: Some(valid_end),
                });
            }
            Err(error) => return Err(QynvexError::Io(error)),
        }

        let data_end = key_len + value_len;
        let payload_crc_expected =
            u32::from_le_bytes(payload[data_end..data_end + 4].try_into().unwrap());
        let mut crc_input = Vec::with_capacity(WAL_RECORD_HEADER_SIZE + data_end);
        crc_input.extend_from_slice(&record_header);
        crc_input.extend_from_slice(&payload[..data_end]);
        let payload_crc_computed = crc32c(&crc_input);
        if payload_crc_expected != payload_crc_computed {
            return Err(QynvexError::CorruptedData);
        }

        let next_expected = expected_lsn
            .checked_add(1)
            .ok_or(QynvexError::LsnExhausted)?;
        if lsn != next_expected {
            return Err(QynvexError::CorruptedData);
        }
        expected_lsn = lsn;

        if lsn <= snapshot_lsn {
            let record_size = (WAL_RECORD_HEADER_SIZE + payload_size) as u64;
            valid_end = valid_end
                .checked_add(record_size)
                .ok_or(QynvexError::LimitExceeded)?;
            continue;
        }

        let key =
            std::str::from_utf8(&payload[..key_len]).map_err(|_| QynvexError::CorruptedData)?;
        let value = &payload[key_len..data_end];

        match operation {
            WalOperation::Insert => {
                storage
                    .insert(key, value)
                    .map_err(|_| QynvexError::CorruptedData)?;
            }
            WalOperation::Update => {
                storage
                    .update(key, value)
                    .map_err(|_| QynvexError::CorruptedData)?;
            }
            WalOperation::Delete => {
                if !value.is_empty() {
                    return Err(QynvexError::CorruptedData);
                }
                let deleted = storage
                    .delete(key)
                    .map_err(|_| QynvexError::CorruptedData)?;
                if !deleted {
                    return Err(QynvexError::CorruptedData);
                }
            }
        }

        let record_size = (WAL_RECORD_HEADER_SIZE + payload_size) as u64;
        valid_end = valid_end
            .checked_add(record_size)
            .ok_or(QynvexError::LimitExceeded)?;
    }
}

fn read_record_header_or_eof(
    file: &mut File,
) -> Result<(Option<[u8; WAL_RECORD_HEADER_SIZE]>, bool), QynvexError> {
    let mut header = [0u8; WAL_RECORD_HEADER_SIZE];
    let bytes = file.read(&mut header[..1])?;
    if bytes == 0 {
        return Ok((None, false));
    }
    match file.read_exact(&mut header[1..]) {
        Ok(()) => Ok((Some(header), false)),
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => Ok((None, true)),
        Err(error) => Err(QynvexError::Io(error)),
    }
}

fn load_snapshot_if_present(path: &Path) -> Result<Option<SnapshotData>, QynvexError> {
    let snapshot_path = path.join(SNAPSHOT_FILE_NAME);
    if !snapshot_path.exists() {
        return Ok(None);
    }

    let mut file = OpenOptions::new().read(true).open(snapshot_path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let snapshot = decode_snapshot(&bytes)?;
    Ok(Some(snapshot))
}

fn decode_snapshot(bytes: &[u8]) -> Result<SnapshotData, QynvexError> {
    if bytes.len() < SNAPSHOT_FIXED_SIZE_WITH_CRC as usize {
        return Err(QynvexError::CorruptedData);
    }
    if bytes.len() as u64 > MAX_SNAPSHOT_SIZE {
        return Err(QynvexError::LimitExceeded);
    }
    if &bytes[0..4] != SNAPSHOT_MAGIC {
        return Err(QynvexError::CorruptedData);
    }

    let version = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
    if version != SNAPSHOT_VERSION {
        return Err(QynvexError::UnsupportedFormat);
    }

    let checksum_offset = bytes.len() - 4;
    let checksum_expected = u32::from_le_bytes(bytes[checksum_offset..].try_into().unwrap());
    let checksum_computed = crc32c(&bytes[..checksum_offset]);
    if checksum_expected != checksum_computed {
        return Err(QynvexError::CorruptedData);
    }

    let mut db_id = [0u8; 16];
    db_id.copy_from_slice(&bytes[6..22]);
    let last_lsn = u64::from_le_bytes(bytes[22..30].try_into().unwrap());
    let pair_count = u64::from_le_bytes(bytes[30..38].try_into().unwrap());

    let mut storage = MemoryStore::default();
    let mut cursor = 38usize;
    for _ in 0..pair_count {
        if cursor + 8 > checksum_offset {
            return Err(QynvexError::CorruptedData);
        }
        let key_len = u32::from_le_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
        let value_len =
            u32::from_le_bytes(bytes[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        validate_lengths(key_len, value_len)?;
        cursor = cursor.checked_add(8).ok_or(QynvexError::LimitExceeded)?;

        let data_end = cursor
            .checked_add(key_len)
            .and_then(|offset| offset.checked_add(value_len))
            .ok_or(QynvexError::LimitExceeded)?;
        if data_end > checksum_offset {
            return Err(QynvexError::CorruptedData);
        }

        let key = std::str::from_utf8(&bytes[cursor..cursor + key_len])
            .map_err(|_| QynvexError::CorruptedData)?;
        let value = &bytes[cursor + key_len..data_end];
        storage
            .insert(key, value)
            .map_err(|_| QynvexError::CorruptedData)?;
        cursor = data_end;
    }

    if cursor != checksum_offset {
        return Err(QynvexError::CorruptedData);
    }

    Ok(SnapshotData {
        db_id,
        last_lsn,
        storage,
    })
}

fn encode_snapshot(
    db_id: [u8; 16],
    last_lsn: u64,
    sorted_entries: &[(String, Vec<u8>)],
) -> Result<Vec<u8>, QynvexError> {
    let pair_count = u64::try_from(sorted_entries.len()).map_err(|_| QynvexError::LimitExceeded)?;
    let mut size = SNAPSHOT_FIXED_SIZE_WITH_CRC;
    for (key, value) in sorted_entries {
        validate_record_sizes(key.as_bytes(), value)?;
        size = size
            .checked_add(8)
            .and_then(|value_size| value_size.checked_add(key.len() as u64))
            .and_then(|value_size| value_size.checked_add(value.len() as u64))
            .ok_or(QynvexError::LimitExceeded)?;
    }
    if size > MAX_SNAPSHOT_SIZE {
        return Err(QynvexError::LimitExceeded);
    }

    let mut bytes = Vec::with_capacity(size as usize);
    bytes.extend_from_slice(SNAPSHOT_MAGIC);
    bytes.extend_from_slice(&SNAPSHOT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&db_id);
    bytes.extend_from_slice(&last_lsn.to_le_bytes());
    bytes.extend_from_slice(&pair_count.to_le_bytes());

    for (key, value) in sorted_entries {
        let key_len = u32::try_from(key.len()).map_err(|_| QynvexError::LimitExceeded)?;
        let value_len = u32::try_from(value.len()).map_err(|_| QynvexError::LimitExceeded)?;
        bytes.extend_from_slice(&key_len.to_le_bytes());
        bytes.extend_from_slice(&value_len.to_le_bytes());
        bytes.extend_from_slice(key.as_bytes());
        bytes.extend_from_slice(value);
    }

    let checksum = crc32c(&bytes);
    bytes.extend_from_slice(&checksum.to_le_bytes());
    Ok(bytes)
}

fn validate_record_sizes(key: &[u8], value: &[u8]) -> Result<(), QynvexError> {
    validate_lengths(key.len(), value.len())
}

fn validate_lengths(key_len: usize, value_len: usize) -> Result<(), QynvexError> {
    if key_len > MAX_KEY_SIZE || value_len > MAX_VALUE_SIZE {
        return Err(QynvexError::LimitExceeded);
    }
    let payload = key_len
        .checked_add(value_len)
        .ok_or(QynvexError::LimitExceeded)?;
    let record_size = WAL_RECORD_FIXED_OVERHEAD
        .checked_add(payload as u64)
        .ok_or(QynvexError::LimitExceeded)?;
    if record_size > u32::MAX as u64 {
        return Err(QynvexError::LimitExceeded);
    }
    Ok(())
}

fn encode_wal_header(db_id: &[u8; 16], base_lsn: u64) -> [u8; WAL_HEADER_SIZE] {
    let mut header = [0u8; WAL_HEADER_SIZE];
    header[0..4].copy_from_slice(WAL_MAGIC);
    header[4..6].copy_from_slice(&WAL_VERSION.to_le_bytes());
    header[6..22].copy_from_slice(db_id);
    header[22..30].copy_from_slice(&base_lsn.to_le_bytes());
    let checksum = crc32c(&header[..30]);
    header[30..34].copy_from_slice(&checksum.to_le_bytes());
    header
}

fn decode_wal_header(wal_file: &File) -> Result<(u64, [u8; 16]), QynvexError> {
    let mut file = wal_file.try_clone()?;
    file.seek(SeekFrom::Start(0))?;

    let mut header = [0u8; WAL_HEADER_SIZE];
    file.read_exact(&mut header)
        .map_err(|_| QynvexError::InvalidDatabase)?;

    if &header[0..4] != WAL_MAGIC {
        return Err(QynvexError::InvalidDatabase);
    }
    let version = u16::from_le_bytes(header[4..6].try_into().unwrap());
    if version != WAL_VERSION {
        return Err(QynvexError::UnsupportedFormat);
    }
    let checksum = u32::from_le_bytes(header[30..34].try_into().unwrap());
    if checksum != crc32c(&header[..30]) {
        return Err(QynvexError::CorruptedData);
    }

    let base_lsn = u64::from_le_bytes(header[22..30].try_into().unwrap());
    let mut db_id = [0u8; 16];
    db_id.copy_from_slice(&header[6..22]);
    Ok((base_lsn, db_id))
}

fn encode_record(
    lsn: u64,
    operation: WalOperation,
    key: &[u8],
    value: &[u8],
) -> Result<Vec<u8>, QynvexError> {
    let key_len = u32::try_from(key.len()).map_err(|_| QynvexError::LimitExceeded)?;
    let value_len = u32::try_from(value.len()).map_err(|_| QynvexError::LimitExceeded)?;

    let data_size = key
        .len()
        .checked_add(value.len())
        .ok_or(QynvexError::LimitExceeded)?;
    let total_size = WAL_RECORD_HEADER_SIZE
        .checked_add(data_size)
        .and_then(|size| size.checked_add(4))
        .ok_or(QynvexError::LimitExceeded)?;

    let mut record = vec![0u8; total_size];
    record[0..8].copy_from_slice(&lsn.to_le_bytes());
    record[8] = operation as u8;
    record[9..13].copy_from_slice(&key_len.to_le_bytes());
    record[13..17].copy_from_slice(&value_len.to_le_bytes());
    let header_checksum = crc32c(&record[0..17]);
    record[17..21].copy_from_slice(&header_checksum.to_le_bytes());
    record[21..21 + key.len()].copy_from_slice(key);
    record[21 + key.len()..21 + key.len() + value.len()].copy_from_slice(value);
    let payload_checksum = crc32c(&record[..total_size - 4]);
    record[total_size - 4..total_size].copy_from_slice(&payload_checksum.to_le_bytes());
    Ok(record)
}

fn sync_directory(path: &Path) -> Result<(), QynvexError> {
    let dir = File::open(path)?;
    dir.sync_all()?;
    Ok(())
}

fn try_lock_exclusive(file: &File) -> Result<(), QynvexError> {
    file.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => QynvexError::DatabaseBusy,
        TryLockError::Error(source) => QynvexError::Io(source),
    })
}

fn to_io_error(error: QynvexError) -> std::io::Error {
    match error {
        QynvexError::Io(source) => source,
        other => std::io::Error::other(other.to_string()),
    }
}
