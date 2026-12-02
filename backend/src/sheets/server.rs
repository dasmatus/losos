//! The HTTP surface nginx reaches only on a Unix socket. Every handler is
//! small: it validates the request, runs the blocking SQLite work on
//! actix's blocking pool, and returns JSON. The caller's identity comes
//! from nginx's `X-Losos-Cloud-*` headers; the socket is group-owned by
//! nginx, so nothing on the box can set those headers to a service it
//! cannot open. Errors are values (String) inside the blocking pool — an
//! actix error is not Send and must never be made there.

use crate::sheets::{archive, excel, store, store::Store};
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct FieldInput {
    name: String,
    kind: String,
}

#[derive(Deserialize)]
struct CellInput {
    row: u64,
    field: String,
    value: Value,
}

#[derive(Deserialize)]
struct QueryInput {
    sql: String,
}

#[derive(Deserialize)]
struct SheetInput {
    name: Option<String>,
    #[serde(rename = "frozenRow")]
    frozen_row: Option<bool>,
    #[serde(rename = "frozenColumn")]
    frozen_column: Option<bool>,
}

#[derive(Deserialize)]
struct RenameInput {
    name: String,
}

#[derive(Deserialize)]
struct StylesInput {
    changes: Value,
}

#[derive(Deserialize)]
struct RowShiftInput {
    row: u64,
    direction: String,
}

#[derive(Deserialize)]
struct MergeInput {
    row: u64,
    field: String,
    rowspan: u64,
    colspan: u64,
}

#[derive(Deserialize)]
struct UnmergeInput {
    row: u64,
    field: String,
}

#[derive(Deserialize)]
struct MdxInput {
    source: String,
}

#[derive(Deserialize)]
struct FormulaInput {
    source: String,
    sheet: String,
}

fn bad(message: impl Into<String>) -> HttpResponse {
    HttpResponse::BadRequest().json(json!({ "error": message.into() }))
}

/// The routes as one App configuration, so in-process tests and the
/// standalone binary serve exactly the same surface.
pub fn configure(prefix: &str, dir: PathBuf) -> impl FnOnce(&mut web::ServiceConfig) {
    let prefix = prefix.to_string();
    move |cfg| {
        cfg.app_data(web::Data::new(dir))
            .route(&format!("{prefix}/health"), web::get().to(health))
            .route(
                &format!("{prefix}/workbooks"),
                web::get().to(list_workbooks),
            )
            .route(
                &format!("{prefix}/workbooks"),
                web::post().to(create_workbook),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets"),
                web::get().to(list_sheets),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets"),
                web::post().to(create_sheet),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}"),
                web::patch().to(update_sheet),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}"),
                web::delete().to(delete_sheet),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/fields"),
                web::post().to(add_field),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/fields/{{field}}"),
                web::patch().to(update_field),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/fields/{{field}}"),
                web::delete().to(delete_field),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/styles"),
                web::put().to(set_styles),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/merges/set"),
                web::post().to(set_merge),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/merges/clear"),
                web::post().to(clear_merge),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/charts"),
                web::get().to(list_charts),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/charts"),
                web::post().to(set_chart),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/charts/{{chart}}"),
                web::delete().to(remove_chart),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/export.csv"),
                web::get().to(export_csv),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/rows"),
                web::get().to(rows),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/rows/shift"),
                web::post().to(shift_row),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/cells"),
                web::put().to(set_cell),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/formula/sql"),
                web::post().to(formula_sql),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/query"),
                web::post().to(query),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/mdx/render"),
                web::post().to(render_mdx),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/export"),
                web::get().to(export),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/export.xlsx"),
                web::get().to(export_xlsx),
            )
            .route(
                &format!("{prefix}/workbooks/{{id}}/export.ods"),
                web::get().to(export_ods),
            )
            .route(
                &format!("{prefix}/import/excel"),
                web::post().to(import_excel),
            )
            .route(
                &format!("{prefix}/import/sheets"),
                web::post().to(import_sheets),
            );
    }
}

async fn health() -> HttpResponse {
    HttpResponse::Ok().json(json!({ "ok": true, "app": "losos-sheets" }))
}

/// Runs a blocking store operation and turns its error into a response.
async fn answer<T: serde::Serialize + Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> HttpResponse {
    answer_with(actix_web::http::StatusCode::OK, work).await
}

async fn answer_with<T: serde::Serialize + Send + 'static>(
    status: actix_web::http::StatusCode,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> HttpResponse {
    match web::block(work).await {
        Ok(Ok(value)) => HttpResponse::build(status).json(value),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().json(json!({ "error": "service busy" })),
    }
}

async fn list_workbooks(data: web::Data<PathBuf>) -> HttpResponse {
    let dir = data.as_ref().clone();
    answer(move || store::list_workbooks(&dir)).await
}

async fn create_workbook(data: web::Data<PathBuf>, body: web::Json<Named>) -> HttpResponse {
    let (dir, name) = (data.as_ref().clone(), body.into_inner().name);
    answer_with(actix_web::http::StatusCode::CREATED, move || {
        store::create_workbook(&dir, &name)
    })
    .await
}

async fn list_sheets(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    answer(move || {
        let store = Store::open(&dir, &id)?;
        let mut out = Vec::new();
        for sheet in store.list_sheets()? {
            let (frozen_row, frozen_column) = store.frozen(&sheet.id)?;
            out.push(json!({
                "id": sheet.id,
                "name": sheet.name,
                "fields": store.fields(&sheet.id)?,
                "frozenRow": frozen_row,
                "frozenColumn": frozen_column,
            }));
        }
        Ok(out)
    })
    .await
}

async fn create_sheet(
    data: web::Data<PathBuf>,
    id: web::Path<String>,
    body: web::Json<Named>,
) -> HttpResponse {
    let (dir, id, name) = (
        data.as_ref().clone(),
        id.into_inner(),
        body.into_inner().name,
    );
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.create_sheet(&name)
    })
    .await
}

async fn update_sheet(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<SheetInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let SheetInput {
        name,
        frozen_row,
        frozen_column,
    } = body.into_inner();
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        if let Some(name) = name {
            store.rename_sheet(&sheet, &name)?;
        }
        store.set_frozen(&sheet, frozen_row, frozen_column)?;
        let (frozen_row, frozen_column) = store.frozen(&sheet)?;
        let info = store
            .list_sheets()?
            .into_iter()
            .find(|s| s.id == sheet)
            .ok_or_else(|| "no such sheet".to_string())?;
        Ok(json!({
            "id": info.id,
            "name": info.name,
            "fields": store.fields(&sheet)?,
            "frozenRow": frozen_row,
            "frozenColumn": frozen_column,
        }))
    })
    .await
}

async fn delete_sheet(data: web::Data<PathBuf>, path: web::Path<(String, String)>) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.remove_sheet(&sheet)
    })
    .await
}

async fn update_field(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String, String)>,
    body: web::Json<RenameInput>,
) -> HttpResponse {
    let (dir, id, sheet, field) = {
        let (id, sheet, field) = path.into_inner();
        (data.as_ref().clone(), id, sheet, field)
    };
    let name = body.into_inner().name;
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.rename_field(&sheet, &field, &name)
    })
    .await
}

async fn delete_field(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String, String)>,
) -> HttpResponse {
    let (dir, id, sheet, field) = {
        let (id, sheet, field) = path.into_inner();
        (data.as_ref().clone(), id, sheet, field)
    };
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.remove_field(&sheet, &field)
    })
    .await
}

async fn set_styles(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<StylesInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let changes = body.into_inner().changes;
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.set_styles(&sheet, &changes)
    })
    .await
}

async fn list_charts(data: web::Data<PathBuf>, path: web::Path<(String, String)>) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    answer(move || {
        let store = Store::open(&dir, &id)?;
        store.charts(&sheet)
    })
    .await
}

async fn set_chart(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<Value>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let value = body.into_inner();
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.set_chart(&sheet, &value)
    })
    .await
}

async fn remove_chart(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String, String)>,
) -> HttpResponse {
    let (dir, id, sheet, chart) = {
        let (id, sheet, chart) = path.into_inner();
        (data.as_ref().clone(), id, sheet, chart)
    };
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.remove_chart(&sheet, &chart)
    })
    .await
}

async fn export_csv(data: web::Data<PathBuf>, path: web::Path<(String, String)>) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let filename = format!("{sheet}.csv");
    let csv = web::block(move || {
        let store = Store::open(&dir, &id)?;
        store.csv(&sheet)
    })
    .await;
    match csv {
        Ok(Ok(text)) => HttpResponse::Ok()
            .content_type("text/csv; charset=utf-8")
            .insert_header((
                "Content-Disposition",
                format!("attachment; filename=\"{filename}\""),
            ))
            .body(text),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn add_field(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<FieldInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let FieldInput { name, kind } = body.into_inner();
    let kind = match store::FieldKind::parse(&kind) {
        Ok(k) => k,
        Err(e) => return bad(e),
    };
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.add_field(&sheet, &name, kind)
    })
    .await
}

async fn rows(data: web::Data<PathBuf>, path: web::Path<(String, String)>) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    answer(move || {
        let store = Store::open(&dir, &id)?;
        store.rows(&sheet)
    })
    .await
}

async fn set_merge(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<MergeInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let MergeInput {
        row,
        field,
        rowspan,
        colspan,
    } = body.into_inner();
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.set_merge(&sheet, row, &field, rowspan, colspan)
    })
    .await
}

async fn clear_merge(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<UnmergeInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let UnmergeInput { row, field } = body.into_inner();
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.clear_merge(&sheet, row, &field)
    })
    .await
}

async fn shift_row(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<RowShiftInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let RowShiftInput { row, direction } = body.into_inner();
    let insert = match direction.as_str() {
        "insert" => true,
        "delete" => false,
        _ => return bad("direction must be insert or delete"),
    };
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.shift_row(&sheet, row, insert)
    })
    .await
}

async fn set_cell(
    data: web::Data<PathBuf>,
    path: web::Path<(String, String)>,
    body: web::Json<CellInput>,
) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let CellInput { row, field, value } = body.into_inner();
    answer(move || {
        let mut store = Store::open(&dir, &id)?;
        store.set_cell(&sheet, row, &field, &value)
    })
    .await
}

async fn formula_sql(
    data: web::Data<PathBuf>,
    id: web::Path<String>,
    body: web::Json<FormulaInput>,
) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let FormulaInput { source, sheet } = body.into_inner();
    answer(move || {
        store::id_ok(&sheet)?;
        let _ = Store::open(&dir, &id)?;
        let sql = losos_sheets_core::to_sql(&source, &format!("s_{sheet}"))?;
        Ok(json!({ "sql": sql }))
    })
    .await
}

async fn query(
    data: web::Data<PathBuf>,
    id: web::Path<String>,
    body: web::Json<QueryInput>,
) -> HttpResponse {
    let (dir, id, sql) = (
        data.as_ref().clone(),
        id.into_inner(),
        body.into_inner().sql,
    );
    answer(move || {
        let store = Store::open(&dir, &id)?;
        store.query(&sql)
    })
    .await
}

async fn render_mdx(id: web::Path<String>, body: web::Json<MdxInput>) -> HttpResponse {
    let _ = id.into_inner();
    let source = body.into_inner().source;
    answer(move || archive::render_mdx(&source)).await
}

async fn export(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let filename = id.clone();
    let bytes = web::block(move || {
        let file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        archive::export_workbook(&dir, &id, file.path())?;
        std::fs::read(file.path()).map_err(|e| e.to_string())
    })
    .await;
    match bytes {
        Ok(Ok(bytes)) => HttpResponse::Ok()
            .content_type("application/x-tar+xz")
            .insert_header((
                "Content-Disposition",
                format!("attachment; filename=\"{filename}.sheets\""),
            ))
            .body(bytes),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn export_xlsx(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let filename = id.clone();
    let bytes = web::block(move || super::export::workbook_to_xlsx(&dir, &id)).await;
    match bytes {
        Ok(Ok(bytes)) => HttpResponse::Ok()
            .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
            .insert_header((
                "Content-Disposition",
                format!("attachment; filename=\"{filename}.xlsx\""),
            ))
            .body(bytes),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn export_ods(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let filename = id.clone();
    let bytes = web::block(move || super::export::workbook_to_ods(&dir, &id)).await;
    match bytes {
        Ok(Ok(bytes)) => HttpResponse::Ok()
            .content_type("application/vnd.oasis.opendocument.spreadsheet")
            .insert_header((
                "Content-Disposition",
                format!("attachment; filename=\"{filename}.ods\""),
            ))
            .body(bytes),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn import_excel(
    data: web::Data<PathBuf>,
    query: web::Query<Named>,
    body: web::Bytes,
) -> HttpResponse {
    if body.len() as u64 > excel::MAX_EXCEL {
        return bad("spreadsheet is too large");
    }
    let (dir, name, bytes) = (
        data.as_ref().clone(),
        query.into_inner().name,
        body.to_vec(),
    );
    let result = web::block(move || {
        let file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        std::fs::write(file.path(), bytes).map_err(|e| e.to_string())?;
        excel::import_excel(file.path(), &dir, &name)
    })
    .await;
    match result {
        Ok(Ok((workbook, notes))) => HttpResponse::Created().json(json!({
            "workbook": workbook,
            "notes": notes,
        })),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn import_sheets(data: web::Data<PathBuf>, body: web::Bytes) -> HttpResponse {
    if body.len() as u64 > archive::MAX_INPUT {
        return bad(".sheets file is too large");
    }
    let (dir, bytes) = (data.as_ref().clone(), body.to_vec());
    let result = web::block(move || {
        let file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        std::fs::write(file.path(), bytes).map_err(|e| e.to_string())?;
        archive::import_sheets(file.path(), &dir)
    })
    .await;
    match result {
        Ok(Ok(workbook)) => HttpResponse::Created().json(workbook),
        Ok(Err(message)) => bad(message),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// The cell types the UI may offer. Kept next to the routes so the page
/// and the box agree on the vocabulary.
pub const KINDS: [&str; 6] = ["text", "number", "boolean", "date", "formula", "mdx"];
