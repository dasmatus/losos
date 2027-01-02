//! Writes that may make a column: a cell, many cells, a named column.

use super::{answer, bad};
use crate::sheets::{shelf::Shelf, store};
use actix_web::{web, HttpResponse};
use losos_workbook_core::requests::{CellInput, CellsInput, ColumnsInput, FieldInput};

/// The handlers of those writes.
pub(super) struct Writes;

impl Writes {
    pub(super) async fn add_field(
        data: web::Data<Shelf>,
        path: web::Path<(String, String)>,
        body: web::Json<FieldInput>,
    ) -> HttpResponse {
        let (dir, id, sheet) = {
            let (id, sheet) = path.into_inner();
            (data.as_ref().clone(), id, sheet)
        };
        let (name, kind) = body.into_inner().into_parts();
        let kind = match store::FieldKind::parse(&kind) {
            Ok(k) => k,
            Err(e) => return bad(e),
        };
        answer(move || {
            let mut store = dir.open(&id)?;
            store.add_field(&sheet, &name, kind)
        })
        .await
    }

    pub(super) async fn set_cell(
        data: web::Data<Shelf>,
        path: web::Path<(String, String)>,
        body: web::Json<CellInput>,
    ) -> HttpResponse {
        let (dir, id, sheet) = {
            let (id, sheet) = path.into_inner();
            (data.as_ref().clone(), id, sheet)
        };
        let (row, field, value) = body.into_inner().into_parts();
        answer(move || {
            let mut store = dir.open(&id)?;
            store.set_cell(&sheet, row, &field, &value)
        })
        .await
    }

    pub(super) async fn set_cells(
        data: web::Data<Shelf>,
        path: web::Path<(String, String)>,
        body: web::Json<CellsInput>,
    ) -> HttpResponse {
        let (dir, (id, sheet)) = (data.as_ref().clone(), path.into_inner());
        let (columns, cells) = body.into_inner().into_parts();
        answer(move || dir.open(&id)?.set_cells(&sheet, &columns, &cells)).await
    }

    pub(super) async fn ensure_columns(
        data: web::Data<Shelf>,
        path: web::Path<(String, String)>,
        body: web::Json<ColumnsInput>,
    ) -> HttpResponse {
        let (dir, (id, sheet)) = (data.as_ref().clone(), path.into_inner());
        let columns = body.into_inner().into_columns();
        answer(move || dir.open(&id)?.ensure_columns(&sheet, &columns)).await
    }
}
