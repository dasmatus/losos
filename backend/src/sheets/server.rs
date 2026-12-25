//! The HTTP surface nginx reaches only on a Unix socket. Every handler is
//! small: it validates the request, runs the blocking SQLite work on
//! actix's blocking pool, and returns JSON. The caller's identity comes
//! from nginx's `X-Losos-Cloud-*` headers; the socket is group-owned by
//! nginx, so nothing on the box can set those headers to a service it
//! cannot open. Errors are values (String) inside the blocking pool — an
//! actix error is not Send and must never be made there.

use crate::sheets::{archive, excel, store, store::Store};
use actix_web::{body::MessageBody, error::BlockingError, web, HttpResponse};
use losos_workbook_core::archive::limits::ArchiveLimit;
use losos_workbook_core::download::Download;
use losos_workbook_core::excel::limits::ExcelLimit;
use losos_workbook_core::requests::{
    CellInput, FieldInput, MdxInput, MergeInput, Named, RenameInput, RowShiftInput, SheetInput,
    StylesInput, UnmergeInput,
};
use serde_json::{json, Value};
use std::path::PathBuf;

mod routes;
use routes::Routes;

fn bad(message: impl Into<String>) -> HttpResponse {
    HttpResponse::BadRequest().json(json!({ "error": message.into() }))
}

/// The routes as one App configuration, so in-process tests and the
/// standalone binary serve exactly the same surface.
pub fn configure(prefix: &str, dir: PathBuf) -> impl FnOnce(&mut web::ServiceConfig) {
    let prefix = prefix.to_string();
    move |cfg| {
        cfg.app_data(web::Data::new(dir))
            .route(&format!("{prefix}/health"), web::get().to(health));
        Routes::workbooks(cfg, &prefix);
        Routes::sheet(cfg, &prefix);
        Routes::workbook(cfg, &prefix);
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

/// What a request is answered with.
struct Reply;

impl Reply {
    /// A file made on the blocking pool, as a download named after `id`.
    fn download<T: MessageBody + 'static>(
        format: Download,
        id: &str,
        made: Result<Result<T, String>, BlockingError>,
    ) -> HttpResponse {
        match made {
            Ok(Ok(body)) => HttpResponse::Ok()
                .content_type(format.content_type())
                .insert_header(("Content-Disposition", format.disposition(id)))
                .body(body),
            Ok(Err(message)) => bad(message),
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
    }
}

async fn export_csv(data: web::Data<PathBuf>, path: web::Path<(String, String)>) -> HttpResponse {
    let (dir, id, sheet) = {
        let (id, sheet) = path.into_inner();
        (data.as_ref().clone(), id, sheet)
    };
    let filename = sheet.clone();
    let csv = web::block(move || {
        let store = Store::open(&dir, &id)?;
        store.csv(&sheet)
    })
    .await;
    Reply::download(Download::Csv, &filename, csv)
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
    let insert = match body.inserts() {
        Ok(insert) => insert,
        Err(e) => return bad(e),
    };
    let row = body.row;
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
    Reply::download(Download::Sheets, &filename, bytes)
}

async fn export_xlsx(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let filename = id.clone();
    let bytes = web::block(move || super::export::workbook_to_xlsx(&dir, &id)).await;
    Reply::download(Download::Xlsx, &filename, bytes)
}

async fn export_ods(data: web::Data<PathBuf>, id: web::Path<String>) -> HttpResponse {
    let (dir, id) = (data.as_ref().clone(), id.into_inner());
    let filename = id.clone();
    let bytes = web::block(move || super::export::workbook_to_ods(&dir, &id)).await;
    Reply::download(Download::Ods, &filename, bytes)
}

async fn import_excel(
    data: web::Data<PathBuf>,
    query: web::Query<Named>,
    body: web::Bytes,
) -> HttpResponse {
    if body.len() as u64 > ExcelLimit::File as u64 {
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
    if body.len() as u64 > ArchiveLimit::Input as u64 {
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
