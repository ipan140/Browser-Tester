use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use super::{
    model::{CreateProjectRequest, Project, UpdateProjectRequest},
    repository,
};

/// Nilai pengganti untuk secret yang tidak boleh dikirim ke client.
/// Sengaja ASCII agar tidak ada masalah encoding di berbagai client.
pub const SECRET_MASK: &str = "********";

/// Samarkan nilai `env_vars` (kredensial login dll) sebelum dikirim ke client.
///
/// Key tetap dikirim supaya UI masih bisa menampilkan daftar variabel,
/// tapi nilainya tidak pernah keluar dari server.
pub fn mask_project(mut project: Project) -> Project {
    project.env_vars = mask_env_vars(&project.env_vars);
    project
}

fn mask_env_vars(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                // Nilai kosong tetap kosong agar tidak terlihat seperti sudah diisi.
                let masked = match v {
                    serde_json::Value::String(s) if s.trim().is_empty() => v.clone(),
                    serde_json::Value::Null => v.clone(),
                    _ => serde_json::Value::String(SECRET_MASK.to_string()),
                };
                out.insert(k.clone(), masked);
            }
            serde_json::Value::Object(out)
        }
        other => other.clone(),
    }
}

/// Saat update, nilai yang masih berupa mask berarti user tidak mengubahnya —
/// pertahankan nilai lama dari database alih-alih menyimpan "••••••".
fn merge_masked_env_vars(incoming: serde_json::Value, existing: &serde_json::Value) -> serde_json::Value {
    let (serde_json::Value::Object(in_map), serde_json::Value::Object(old_map)) = (&incoming, existing) else {
        return incoming;
    };

    let mut out = serde_json::Map::new();
    for (k, v) in in_map {
        let is_mask = matches!(v, serde_json::Value::String(s) if s == SECRET_MASK);
        if is_mask {
            if let Some(old) = old_map.get(k) {
                out.insert(k.clone(), old.clone());
                continue;
            }
            // Mask tanpa nilai lama: buang, jangan simpan placeholder.
            continue;
        }
        out.insert(k.clone(), v.clone());
    }
    serde_json::Value::Object(out)
}

pub async fn list_projects(db: &PgPool) -> AppResult<Vec<Project>> {
    let projects = repository::list_projects(db).await?;
    Ok(projects.into_iter().map(mask_project).collect())
}

/// Versi internal: TIDAK menyamarkan secret.
/// Dipakai runner untuk mengisi `{{ENV_VAR}}` saat menjalankan tes.
pub async fn get_project_internal(db: &PgPool, id: Uuid) -> AppResult<Project> {
    repository::get_project(db, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Project {id} not found")))
}

pub async fn get_project(db: &PgPool, id: Uuid) -> AppResult<Project> {
    Ok(mask_project(get_project_internal(db, id).await?))
}

pub async fn create_project(db: &PgPool, req: CreateProjectRequest) -> AppResult<Project> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Project name cannot be empty".into()));
    }
    let project = repository::create_project(db, req).await?;
    Ok(mask_project(project))
}

pub async fn update_project(
    db: &PgPool,
    id: Uuid,
    mut req: UpdateProjectRequest,
) -> AppResult<Project> {
    // Pertahankan secret lama bila client mengirim balik nilai bertopeng.
    if let Some(incoming) = req.env_vars.take() {
        let existing = repository::get_project(db, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Project {id} not found")))?;
        req.env_vars = Some(merge_masked_env_vars(incoming, &existing.env_vars));
    }

    let project = repository::update_project(db, id, req)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Project {id} not found")))?;
    Ok(mask_project(project))
}

pub async fn delete_project(db: &PgPool, id: Uuid) -> AppResult<()> {
    let deleted = repository::delete_project(db, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Project {id} not found")));
    }
    Ok(())
}