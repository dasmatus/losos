//! The files each service manager reads.

use super::Background;

impl Background {
    pub(super) fn unit(&self) -> String {
        let line: Vec<String> = std::iter::once(self.program.to_string_lossy().into_owned())
            .chain(self.arguments.iter().cloned())
            .map(|part| Background::for_systemd(&part))
            .collect();
        format!(
            "[Unit]\nDescription=LosOS Cloud sync\nAfter=network.target\n\n\
             [Service]\nExecStart={}\nRestart=on-failure\nRestartSec=30\nNice=10\n\
             IOSchedulingClass=idle\n\n[Install]\nWantedBy=default.target\n",
            line.join(" ")
        )
    }

    fn for_systemd(part: &str) -> String {
        let part = part
            .replace('\\', r"\\")
            .replace('"', "\\\"")
            .replace('%', "%%")
            .replace('$', "$$");
        format!("\"{part}\"")
    }

    pub(super) fn agent(&self) -> String {
        let line: Vec<String> = std::iter::once(self.program.to_string_lossy().into_owned())
            .chain(self.arguments.iter().cloned())
            .map(|part| format!("    <string>{}</string>", Background::for_xml(&part)))
            .collect();
        let line = line.join("\n");
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
             \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict>\n  <key>Label</key><string>{}</string>\n  \
             <key>ProgramArguments</key><array>\n{line}\n  </array>\n  \
             <key>RunAtLoad</key><true/>\n  \
             <key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>\n  \
             <key>ProcessType</key><string>Background</string>\n</dict></plist>\n",
            self.name
        )
    }

    fn for_xml(part: &str) -> String {
        part.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    pub(super) fn windows_line(&self) -> String {
        std::iter::once(self.program.to_string_lossy().into_owned())
            .chain(self.arguments.iter().cloned())
            .map(|part| format!("\"{part}\""))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use super::*;

    fn background() -> Background {
        let env = HashMap::from([("HOME".to_string(), "/home/eva".to_string())]);
        let program = Path::new("/home/eva/my \"bin\"/losos");
        let arguments = ["sync", "--watch", "--host", "https://a.local/%h?x=1&y"];
        Background::new("https://a.local", program, &arguments, &env).unwrap()
    }

    #[test]
    fn the_unit_quotes_what_systemd_reads() {
        let unit = background().unit();
        assert!(unit.contains(
            "ExecStart=\"/home/eva/my \\\"bin\\\"/losos\" \"sync\" \"--watch\" \
             \"--host\" \"https://a.local/%%h?x=1&y\"\n"
        ));
    }

    #[test]
    fn the_agent_is_xml_and_each_box_has_its_own() {
        let agent = background().agent();
        assert!(agent.contains("<string>https://a.local/%h?x=1&amp;y</string>"));
        let env = HashMap::from([("HOME".to_string(), "/home/eva".to_string())]);
        let other = Background::new("https://b.local", Path::new("/x"), &[], &env).unwrap();
        assert_ne!(other.name, background().name);
        assert!(!other.is_on());
    }
}
