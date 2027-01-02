//! The sheets service's routes, in three groups.

use super::writes::Writes;
use super::{
    clear_merge, create_sheet, create_workbook, delete_field, delete_sheet, export, export_csv,
    export_ods, export_xlsx, import_excel, import_sheets, list_charts, list_sheets, list_workbooks,
    remove_chart, render_mdx, rows, set_chart, set_merge, set_styles, shift_row, update_field,
    update_sheet,
};
use actix_web::web;

/// Where each route of the service goes.
pub(super) struct Routes;

impl Routes {
    /// The workbooks and their sheets.
    pub(super) fn workbooks(cfg: &mut web::ServiceConfig, prefix: &str) {
        cfg.route(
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
        );
    }

    /// A sheet's fields, styles, merges, charts, rows and cells.
    pub(super) fn sheet(cfg: &mut web::ServiceConfig, prefix: &str) {
        cfg.route(
            &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/fields"),
            web::post().to(Writes::add_field),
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
            web::put().to(Writes::set_cell),
        )
        .route(
            &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/cells/many"),
            web::put().to(Writes::set_cells),
        )
        .route(
            &format!("{prefix}/workbooks/{{id}}/sheets/{{sheet}}/columns"),
            web::put().to(Writes::ensure_columns),
        );
    }

    /// MDX previews, exports and imports.
    pub(super) fn workbook(cfg: &mut web::ServiceConfig, prefix: &str) {
        cfg.route(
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
