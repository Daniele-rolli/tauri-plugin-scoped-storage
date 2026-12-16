use tauri::{AppHandle, Manager, Runtime};

use crate::{error::ScopedStorageError, models::*, path::normalize_relative_path, ScopedStorage};

fn normalize_folder_id(folder_id: &str) -> Result<String, ScopedStorageError> {
    let normalized = folder_id.trim();
    if normalized.is_empty() {
        return Err(ScopedStorageError::InvalidArgument(
            "folder_id must not be empty".to_string(),
        ));
    }

    Ok(normalized.to_string())
}

fn normalize_required_path(path: &str) -> Result<String, ScopedStorageError> {
    let normalized = normalize_relative_path(path)?;
    if normalized.is_empty() {
        return Err(ScopedStorageError::InvalidPath(
            "path must not be empty".to_string(),
        ));
    }
    Ok(normalized)
}

fn normalize_optional_path(path: Option<String>) -> Result<Option<String>, ScopedStorageError> {
    path.map(|value| normalize_relative_path(&value))
        .transpose()
        .map(|value| value.filter(|path| !path.is_empty()))
}

fn ensure_distinct_transfer(
    operation: &str,
    from_folder_id: &str,
    from_path: &str,
    to_folder_id: &str,
    to_path: &str,
) -> Result<(), ScopedStorageError> {
    if from_folder_id == to_folder_id && from_path == to_path {
        return Err(ScopedStorageError::InvalidArgument(format!(
            "{operation} source and destination must differ"
        )));
    }

    Ok(())
}

/// Run a blocking native call on the blocking pool, never on the caller's thread.
///
/// Tauri runs synchronous commands on the main thread. On iOS an iCloud
/// coordinated read or folder enumeration can take seconds (or wait for a
/// download), so the main thread sat inside the mobile-plugin response wait,
/// froze the UI and was killed by the watchdog when the app was backgrounded.
async fn offload<R, T, F>(app: AppHandle<R>, task: F) -> Result<T, ScopedStorageError>
where
    R: Runtime,
    T: Send + 'static,
    F: FnOnce(&ScopedStorage<R>) -> Result<T, ScopedStorageError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<ScopedStorage<R>>();
        task(state.inner())
    })
    .await
    .map_err(|error| ScopedStorageError::Native(format!("scoped storage task failed: {error}")))?
}

#[tauri::command]
pub async fn pick_folder<R: Runtime>(
    app: AppHandle<R>,
) -> Result<FolderHandle, ScopedStorageError> {
    app.state::<ScopedStorage<R>>()
        .inner()
        .pick_folder_async()
        .await
}

#[tauri::command]
pub async fn forget_folder<R: Runtime>(
    app: AppHandle<R>,
    folder_id: String,
) -> Result<(), ScopedStorageError> {
    let folder_id = normalize_folder_id(&folder_id)?;
    offload(app, move |storage| storage.forget_folder(folder_id)).await
}

#[tauri::command]
pub async fn list_folders<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<FolderHandle>, ScopedStorageError> {
    offload(app, |storage| storage.list_folders()).await
}

#[tauri::command]
pub async fn get_folder_info<R: Runtime>(
    app: AppHandle<R>,
    mut req: FolderIdRequest,
) -> Result<FolderHandle, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    offload(app, move |storage| storage.get_folder_info(req)).await
}

#[tauri::command]
pub async fn read_dir<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadDirRequest,
) -> Result<Vec<DirEntry>, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_optional_path(req.path.take())?;
    offload(app, move |storage| storage.read_dir(req)).await
}

#[tauri::command]
pub async fn stat<R: Runtime>(
    app: AppHandle<R>,
    mut req: StatRequest,
) -> Result<FileStat, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.stat(req)).await
}

#[tauri::command]
pub async fn exists<R: Runtime>(
    app: AppHandle<R>,
    mut req: ExistsRequest,
) -> Result<ExistsResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.exists(req)).await
}

#[tauri::command]
pub async fn read_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadFileRequest,
) -> Result<ReadFileResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.read_file(req)).await
}

#[tauri::command]
pub async fn write_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: WriteFileRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.write_file(req)).await
}

#[tauri::command]
pub async fn read_text_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadTextFileRequest,
) -> Result<ReadTextFileResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.read_text_file(req)).await
}

#[tauri::command]
pub async fn read_text_file_lines<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadTextFileRequest,
) -> Result<ReadTextFileLinesResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.read_text_file_lines(req)).await
}

#[tauri::command]
pub async fn write_text_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: WriteTextFileRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.write_text_file(req)).await
}

#[tauri::command]
pub async fn append_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: AppendFileRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.append_file(req)).await
}

#[tauri::command]
pub async fn mkdir<R: Runtime>(
    app: AppHandle<R>,
    mut req: MkdirRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.mkdir(req)).await
}

#[tauri::command]
pub async fn remove_file<R: Runtime>(
    app: AppHandle<R>,
    mut req: RemoveFileRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.remove_file(req)).await
}

#[tauri::command]
pub async fn remove_dir<R: Runtime>(
    app: AppHandle<R>,
    mut req: RemoveDirRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.remove_dir(req)).await
}

#[tauri::command]
pub async fn copy<R: Runtime>(
    app: AppHandle<R>,
    mut req: CopyRequest,
) -> Result<(), ScopedStorageError> {
    req.from_folder_id = normalize_folder_id(&req.from_folder_id)?;
    req.to_folder_id = normalize_folder_id(&req.to_folder_id)?;
    req.from_path = normalize_required_path(&req.from_path)?;
    req.to_path = normalize_required_path(&req.to_path)?;
    ensure_distinct_transfer(
        "copy",
        &req.from_folder_id,
        &req.from_path,
        &req.to_folder_id,
        &req.to_path,
    )?;
    offload(app, move |storage| storage.copy(req)).await
}

#[tauri::command]
pub async fn mv<R: Runtime>(
    app: AppHandle<R>,
    mut req: MoveRequest,
) -> Result<(), ScopedStorageError> {
    req.from_folder_id = normalize_folder_id(&req.from_folder_id)?;
    req.to_folder_id = normalize_folder_id(&req.to_folder_id)?;
    req.from_path = normalize_required_path(&req.from_path)?;
    req.to_path = normalize_required_path(&req.to_path)?;
    ensure_distinct_transfer(
        "move",
        &req.from_folder_id,
        &req.from_path,
        &req.to_folder_id,
        &req.to_path,
    )?;
    offload(app, move |storage| storage.mv(req)).await
}

#[tauri::command]
pub async fn rename<R: Runtime>(
    app: AppHandle<R>,
    mut req: RenameRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.from_path = normalize_required_path(&req.from_path)?;
    req.to_path = normalize_required_path(&req.to_path)?;
    ensure_distinct_transfer(
        "rename",
        &req.folder_id,
        &req.from_path,
        &req.folder_id,
        &req.to_path,
    )?;
    offload(app, move |storage| storage.rename(req)).await
}

#[tauri::command]
pub async fn truncate<R: Runtime>(
    app: AppHandle<R>,
    mut req: TruncateRequest,
) -> Result<(), ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_required_path(&req.path)?;
    offload(app, move |storage| storage.truncate(req)).await
}

#[tauri::command]
pub async fn warm_folder<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadDirRequest,
) -> Result<WarmFolderResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_optional_path(req.path.take())?;
    offload(app, move |storage| storage.warm_folder(req)).await
}

#[tauri::command]
pub async fn warm_status<R: Runtime>(
    app: AppHandle<R>,
    mut req: ReadDirRequest,
) -> Result<WarmStatusResponse, ScopedStorageError> {
    req.folder_id = normalize_folder_id(&req.folder_id)?;
    req.path = normalize_optional_path(req.path.take())?;
    offload(app, move |storage| storage.warm_status(req)).await
}

#[cfg(test)]
mod tests {
    use super::{ensure_distinct_transfer, normalize_folder_id, normalize_optional_path};
    use crate::error::ScopedStorageError;

    #[test]
    fn rejects_blank_folder_ids() {
        let error = normalize_folder_id("   ").unwrap_err();
        assert!(
            matches!(error, ScopedStorageError::InvalidArgument(message) if message == "folder_id must not be empty")
        );
    }

    #[test]
    fn blank_optional_paths_become_none() {
        let path = normalize_optional_path(Some("  ".into())).unwrap();
        assert_eq!(path, None);
    }

    #[test]
    fn rejects_same_source_and_destination() {
        let error =
            ensure_distinct_transfer("move", "folder-1", "notes/a.txt", "folder-1", "notes/a.txt")
                .unwrap_err();
        assert!(
            matches!(error, ScopedStorageError::InvalidArgument(message) if message == "move source and destination must differ")
        );
    }
}
