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
mod tests;
