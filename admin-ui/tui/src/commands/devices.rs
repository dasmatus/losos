//! `losos cloud setup` and `losos repos setup`.

use super::{pick_host, transport_for, Event, Io};
use crate::computer::{Done, Service};
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::HostKind;

impl Io {
    pub(super) fn device_setup(
        &mut self,
        host: Option<&str>,
        service: Service,
        device: Option<&str>,
    ) -> Result<u8> {
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        if record.kind() != HostKind::Box {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.computer.notBox", url = record.url()),
            ));
        }
        let session = transport_for(self, &record)?;
        let computer = self.computer();
        let device = computer.device_name(device);
        let done = match service {
            Service::Cloud => computer.cloud_setup(&record, session.as_ref(), &device)?,
            Service::Repos => computer.git_setup(&record, session.as_ref(), &device)?,
        };
        if self.json() {
            self.event(&Event::SetUp {
                service: service.key().to_string(),
                location: done.location().clone(),
                user: done.into_user(),
                device,
            });
        } else {
            self.say_set_up(service, &done, &device);
        }
        Ok(0)
    }

    fn say_set_up(&mut self, service: Service, done: &Done, device: &str) {
        match service {
            Service::Cloud => {
                self.line(tr!("tui.computer.cloudDone", device = device));
                self.line(tr!("tui.computer.cloudWhere", location = done.location()));
                if done.own_certificate() {
                    self.line(tr!("tui.computer.cloudCertificate"));
                }
                self.line(tr!("tui.computer.cloudRevoke", device = device));
            }
            Service::Repos => {
                self.line(tr!("tui.computer.gitDone", device = device));
                self.line(tr!(
                    "tui.computer.gitWhere",
                    location = format!("{}{}/<repository>.git", done.location(), done.user())
                ));
                self.line(tr!("tui.computer.gitRevoke", device = device));
            }
        }
    }
}
