//! What an install leaves behind, checked file by file.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::{Desk, SELF, ZED};

impl Desk {
    /// After an install: the tools that keep a settings file have the
    /// entry in their own shape, and everything else in the file as it was.
    pub(super) fn files_in_place(&self) {
        // Zed: the entry in its own shape, everything else byte for byte.
        let zed = self.read(".config/zed/settings.json");
        for kept in [
            "// Zed settings",
            "// the dark one",
            "/* the owner's own */",
            "\"github\"",
        ] {
            assert!(zed.contains(kept), "{kept} lost:\n{zed}");
        }
        let zed_entry = losos::agents::jsonc::get(&zed, &["context_servers"], "losos")
            .unwrap()
            .unwrap();
        assert_eq!(zed_entry, self.launch());
        // ... and the file as it was is kept.
        let backups: Vec<PathBuf> =
            std::fs::read_dir(self.path(".local/share/losos/companion/backups/zed"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(std::fs::read_to_string(&backups[0]).unwrap(), ZED);

        // opencode: its JSONC file, its own shape.
        let opencode = self.read(".config/opencode/opencode.jsonc");
        assert!(opencode.contains("// opencode, with JSONC"), "{opencode}");
        assert_eq!(
            losos::agents::jsonc::get(&opencode, &["mcp"], "losos")
                .unwrap()
                .unwrap(),
            json!({ "type": "local", "command": [SELF, "mcp", "--host", self.host.url()], "enabled": true })
        );
        // Cursor and VS Code: files made where there were none.
        assert_eq!(
            self.json(".cursor/mcp.json")["mcpServers"]["losos"],
            self.launch()
        );
        let mut typed = self.launch();
        typed["type"] = json!("stdio");
        assert_eq!(
            self.json(".config/Code/User/mcp.json")["servers"]["losos"],
            typed
        );
    }

    /// After an install: the plugin tools were handed the companion through
    /// their own commands, and its files are where they look.
    pub(super) fn plugins_in_place(&self) {
        // The plugin tools were handed the plugin through their own commands.
        let companion_dir = self.path(".local/share/losos/companion");
        let log = self.log();
        let at = |id: &str| companion_dir.join(id).display().to_string();
        for line in [
            format!("claude plugin marketplace add {0} @ {0}", at("claude-code")),
            format!("claude plugin install losos@losos @ {}", at("claude-code")),
            format!("codex plugin marketplace add {0} @ {0}", at("codex")),
            format!("codex plugin add losos@losos @ {}", at("codex")),
            format!(
                "gemini extensions install --consent --skip-settings {0} @ {0}",
                at("gemini")
            ),
            format!("copilot plugin install losos@losos @ {}", at("copilot")),
        ] {
            assert!(log.contains(&line), "{line} missing:\n{log}");
        }
        let plugin = companion_dir.join("claude-code/plugins/losos");
        let mcp: Value =
            serde_json::from_str(&std::fs::read_to_string(plugin.join(".mcp.json")).unwrap())
                .unwrap();
        assert_eq!(mcp["mcpServers"]["losos"], self.launch());
        assert!(plugin.join("skills/losos/SKILL.md").is_file());
        let codex: Value = serde_json::from_str(
            &std::fs::read_to_string(
                companion_dir.join("codex/plugins/losos/.codex-plugin/plugin.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(codex["mcpServers"], "./.mcp.json");
        assert!(codex["interface"]["displayName"].is_string());
        let gemini = self.json(".gemini/extensions/losos/gemini-extension.json");
        assert_eq!(gemini["mcpServers"]["losos"], self.launch());
        // Gemini CLI asks before it installs from a folder it does not trust:
        // the companion's folder is trusted, and the owner's own list stays.
        let trust = self.json(".gemini/trustedFolders.json");
        let gemini_dir = std::fs::canonicalize(at("gemini")).unwrap();
        assert_eq!(trust[gemini_dir.display().to_string()], "TRUST_FOLDER");
        assert_eq!(trust["/home/me/work"], "TRUST_FOLDER");
    }
}
