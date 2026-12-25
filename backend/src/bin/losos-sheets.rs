//! LosOS Sheets: the spreadsheet service and the owner's file converter.
//!
//!   losos-sheets serve --root /var/lib/losos-sheets --socket /run/losos-sheets/http.sock
//!   losos-sheets import-excel budget.xlsx --root /var/lib/losos-sheets --name Budget
//!   losos-sheets export <workbook-id> --root /var/lib/losos-sheets --out budget.sheets
//!   losos-sheets export-xlsx <workbook-id> --root /var/lib/losos-sheets --out budget.xlsx
//!   losos-sheets export-ods <workbook-id> --root /var/lib/losos-sheets --out budget.ods
//!   losos-sheets import-sheets budget.sheets --root /var/lib/losos-sheets
//!   losos-sheets render-mdx cell.mdx

use actix_web::{App, HttpServer};
use anyhow::Result;
use clap::{Parser, Subcommand};
use losos_ctl::sheets::{archive, excel, server};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "LosOS Sheets: a database that is also a spreadsheet")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Serve the grid on a Unix socket for nginx.
    Serve {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        socket: PathBuf,
        /// The nginx location prefix; must match modules/sheets.nix.
        #[arg(long, default_value = "/sheets/api")]
        prefix: String,
    },
    /// Convert an .xlsx/.xlsm/.xls file into a native workbook.
    ImportExcel {
        file: PathBuf,
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        name: String,
    },
    /// Write a workbook as a .sheets (tar.xz) file.
    Export {
        id: String,
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a workbook as an Excel .xlsx file.
    ExportXlsx {
        id: String,
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a workbook as an `OpenDocument` .ods file.
    ExportOds {
        id: String,
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Read a .sheets file into a new workbook.
    ImportSheets {
        file: PathBuf,
        #[arg(long)]
        root: PathBuf,
    },
    /// Render an MDX cell through the box's sanitizer, as JSON.
    RenderMdx { file: PathBuf },
}

fn main() -> Result<()> {
    losos_trace::Stderr::init("info");
    let cli = Cli::parse();
    match cli.command {
        Commands::Serve {
            root,
            socket,
            prefix,
        } => {
            fs::create_dir_all(&root)?;
            let _ = fs::remove_file(&socket);
            actix_web::rt::System::new().block_on(async move {
                let server = HttpServer::new(move || {
                    App::new().configure(server::configure(&prefix, root.clone()))
                })
                .workers(1)
                .bind_uds(&socket)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&socket, fs::Permissions::from_mode(0o660))?;
                }
                server.run().await?;
                Ok(())
            })
        }
        Commands::ImportExcel { file, root, name } => {
            let (workbook, notes) =
                excel::import_excel(&file, &root, &name).map_err(anyhow::Error::msg)?;
            println!("{} {}", workbook.id(), workbook.name());
            for note in notes {
                println!(
                    "note: {}: {:?}: {}",
                    note.sheet(),
                    note.cell(),
                    note.message()
                );
            }
            Ok(())
        }
        Commands::Export { id, root, out } => {
            archive::export_workbook(&root, &id, &out).map_err(anyhow::Error::msg)?;
            println!("{}", out.display());
            Ok(())
        }
        Commands::ExportXlsx { id, root, out } => {
            let bytes = losos_ctl::sheets::export::workbook_to_xlsx(&root, &id)
                .map_err(anyhow::Error::msg)?;
            std::fs::write(&out, bytes)?;
            println!("{}", out.display());
            Ok(())
        }
        Commands::ExportOds { id, root, out } => {
            let bytes = losos_ctl::sheets::export::workbook_to_ods(&root, &id)
                .map_err(anyhow::Error::msg)?;
            std::fs::write(&out, bytes)?;
            println!("{}", out.display());
            Ok(())
        }
        Commands::ImportSheets { file, root } => {
            let workbook = archive::import_sheets(&file, &root).map_err(anyhow::Error::msg)?;
            println!("{} {}", workbook.id(), workbook.name());
            Ok(())
        }
        Commands::RenderMdx { file } => {
            let source = fs::read_to_string(file)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &archive::render_mdx(&source).map_err(anyhow::Error::msg)?
                )?
            );
            Ok(())
        }
    }
}
