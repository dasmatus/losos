//! Looking for the project's file, and trying it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_states::State;
use serde_json::Value;

use super::{Lososifier, Markdown, Places, ProjectFile};
use crate::repair::End;
use crate::{Ask, Fault, Hands, Image, Images, Kind, Repair, Service};

impl<H: Hands> Repair<'_, H> {
    /// The project's own file, tried. `None` when there is none that fits,
    /// and a model is the next to ask.
    pub(crate) fn project(&self, service: &Service) -> Option<End> {
        let now = self.hands().now();
        let may_look = self.hands().book(|book| book.may_look(service, now));
        if !may_look {
            return None;
        }
        let ours = self.hands().settled(service)?;
        let mut has_heard = false;
        let images = Images::of(service.compose()).unwrap_or_default();
        let file = images
            .iter()
            .find_map(|image| self.find(service, &ours, image, &mut has_heard));
        if has_heard {
            self.note(|attempt| attempt.set_looked(true));
        }
        let file = file?;
        if let Err(Fault) = self.hands().adopt(service, &file) {
            return None;
        }
        self.note(|attempt| attempt.set_sources([file.page().clone()].into()));
        Some(self.outcome(service.kind(), service.id()))
    }

    fn find(
        &self,
        service: &Service,
        ours: &Value,
        image: &Image,
        has_heard: &mut bool,
    ) -> Option<ProjectFile> {
        let places = Places::of(image)?;
        let mut repository = places.repository();
        if let Some((ask, page)) = places.hub() {
            let text = self.text(&ask, has_heard);
            let hub: Value = serde_json::from_str(&text).unwrap_or_default();
            let readme = hub["full_description"].as_str().unwrap_or_default();
            let readme = Markdown::of(readme);
            if let Some(file) = self.first(service, ours, &readme.compose_files(), &page) {
                return Some(file);
            }
            repository = readme.repository(places.owner(), places.name());
        }
        for (ask, page) in Places::files(&repository?) {
            let text = self.text(&ask, has_heard);
            let files = if page.ends_with("/README.md") {
                Markdown::of(&text).compose_files()
            } else {
                [text].into()
            };
            if let Some(file) = self.first(service, ours, &files, &page) {
                return Some(file);
            }
        }
        None
    }

    /// What is on a page anyone can open, empty without it.
    fn text(&self, ask: &Ask, has_heard: &mut bool) -> String {
        let (reply, body) = self.hands().fetch(ask);
        *has_heard |= reply.is_heard();
        if reply.is_found() {
            body
        } else {
            String::new()
        }
    }

    /// The first of `files` that fits this service, the box's rules and the
    /// rule that every image is public.
    fn first(
        &self,
        service: &Service,
        ours: &Value,
        files: &[String],
        page: &str,
    ) -> Option<ProjectFile> {
        let lososifier = Lososifier::new(ours, service.kind() == Kind::Store);
        let fitted = files.iter().filter_map(|text| {
            let theirs = self.hands().read(text)?;
            let mut draw = |chars: usize| self.hands().secret(chars);
            lososifier.run(&theirs, &mut draw).ok()
        });
        let all: Vec<Value> = fitted.flatten().collect();
        let found = all.into_iter().find(|compose| {
            compose != ours
                && self.hands().fits(service, compose)
                && self.is_public(compose).is_ok()
        });
        found.map(|compose| ProjectFile::new(page.into(), compose))
    }

    /// How the try of a project's file is told.
    pub(crate) fn tried(works: bool) -> End {
        if works {
            End::new(State::Done, "projectFile")
        } else {
            End::new(State::Failed, "projectNoHelp")
        }
    }
}
