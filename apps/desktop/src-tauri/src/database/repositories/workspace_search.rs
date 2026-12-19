//! Read-only palette projections. SQL fragments are constants. User text is
//! always bound and matched literally, including percent and underscore.
use crate::error::AppError;
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Serialize, sqlx::FromRow)]
pub struct Hit {
    section: String,
    id: String,
    title: String,
    subtitle: Option<String>,
    matches: i64,
}

#[derive(Default, Serialize)]
pub struct SearchResults {
    hits: Vec<Hit>,
    failed: Vec<String>,
}

const SOURCES:[(&str,&str);6]=[
("projects","SELECT id,title,description subtitle,description body,created_at ordering FROM research_projects WHERE workspace_id=?"),
("documents","SELECT d.id,d.title,d.project_id subtitle,d.content body,d.created_at ordering FROM research_documents d JOIN research_projects p ON p.id=d.project_id WHERE p.workspace_id=?"),
("reports","SELECT r.id,r.title,r.project_id subtitle,r.content body,r.created_at ordering FROM research_reports r JOIN research_projects p ON p.id=r.project_id WHERE p.workspace_id=?"),
("theses","SELECT id,title,status subtitle,thesis body,updated_at ordering FROM investment_theses WHERE workspace_id=?"),
("knowledge","SELECT id,name title,entity_type subtitle,description body,name ordering FROM knowledge_entities WHERE workspace_id=?"),
("artifacts","SELECT id,artifact_type title,status subtitle,coalesce(error,'')||char(10)||coalesce(input,'')||char(10)||coalesce(output,'') body,created_at ordering FROM artifacts WHERE workspace_id=?"),
];

pub async fn search(
    pool: &SqlitePool,
    workspace: &str,
    query: &str,
) -> Result<SearchResults, AppError> {
    let needle = query.trim().to_lowercase();
    if workspace.trim().is_empty()
        || workspace.len() > 256
        || needle.is_empty()
        || needle.chars().count() > 512
    {
        return Err(AppError::Validation(
            "Invalid search scope or query length".into(),
        ));
    }
    let mut results = SearchResults::default();
    for (section, source) in SOURCES {
        let direction = if section == "knowledge" {
            "ASC"
        } else {
            "DESC"
        };
        let sql=format!("SELECT ? section,id,title,substr(subtitle,1,256) subtitle,count(*) OVER() matches FROM ({source})
            WHERE instr(lower(title),?)>0 OR instr(lower(body),?)>0 ORDER BY ordering {direction},id LIMIT 20");
        match sqlx::query_as::<_, Hit>(&sql)
            .bind(section)
            .bind(workspace)
            .bind(&needle)
            .bind(&needle)
            .fetch_all(pool)
            .await
        {
            Ok(rows) => results.hits.extend(rows),
            Err(_) => {
                tracing::warn!(section, "Search source unavailable");
                results.failed.push(section.into());
            }
        }
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn search_limits_results_and_isolates_workspaces() {
        let pool = super::super::test_support::setup_test_db().await;
        sqlx::query("INSERT INTO workspaces(id,name) VALUES ('a','A'),('b','B')")
            .execute(&pool)
            .await
            .unwrap();
        for i in 0..22 {
            sqlx::query("INSERT INTO research_projects(id,workspace_id,title,status,created_at,updated_at) VALUES (?,?,?,'active',datetime('now'),datetime('now'))")
                .bind(i.to_string()).bind(if i==0{"b"}else{"a"}).bind("GPU 研究%").execute(&pool).await.unwrap();
        }
        let result = search(&pool, "a", "gpu 研究%").await.unwrap();
        assert!(result.failed.is_empty(), "{:?}", result.failed);
        assert_eq!(result.hits.len(), 20);
        assert_eq!(result.hits[0].matches, 21);
        assert!(result.hits.iter().all(|h| h.id != "0"));
        assert!(search(&pool, "a", "  ").await.is_err());
    }
}
