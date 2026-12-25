//! A speedrun upload or receive, piped through `speedrun serve` the
//! way git's service calls are.

use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use losos_forge_core::wire::{Service, Verb};
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};

use super::super::server::{self, State};
use super::speedrun::{RepoPath, SpeedrunCalls};
use super::{authorize, internal, pushed, Allowed, Answer};

impl SpeedrunCalls {
    /// Who may call, and a refusal for whoever may not.
    fn admit(
        req: &HttpRequest,
        state: &State,
        path: RepoPath,
        service: Service,
    ) -> Result<(PathBuf, Allowed), Box<HttpResponse>> {
        let (owner, repo) = path.into_inner();
        let bin = state
            .config()
            .speedrun
            .clone()
            .ok_or_else(|| Box::new(Self::git_only()))?;
        let allowed = authorize(req, state, &owner, &repo, service, false)
            .map_err(|fail| Box::new(actix_web::ResponseError::error_response(&fail)))?;
        if allowed.own_branches.is_some() {
            // Kept to their own branches: checked on git's push commands.
            return Err(Box::new(
                HttpResponse::Forbidden()
                    .json(server::message("Push to your branches here with git.")),
            ));
        }
        let kind = req
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok());
        if kind != Some(Verb::content_type()) {
            let expected = format!("Expected {}.", Verb::content_type());
            return Err(Box::new(
                HttpResponse::UnsupportedMediaType().json(server::message(&expected)),
            ));
        }
        Ok((bin, allowed))
    }

    /// Start speedrun and feed it the request body as it comes.
    fn start(
        mut cmd: Command,
        mut payload: web::Payload,
    ) -> Result<(Child, tokio::process::ChildStdout), Box<HttpResponse>> {
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        let mut child = cmd.spawn().map_err(|e| Box::new(internal(e)))?;
        let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(Box::new(internal("speedrun has no pipes")));
        };
        actix_web::rt::spawn(async move {
            while let Some(Ok(chunk)) = payload.next().await {
                if stdin.write_all(&chunk).await.is_err() {
                    return;
                }
            }
            let _ = stdin.shutdown().await;
        });
        Ok((child, stdout))
    }

    pub(super) async fn rpc(
        req: HttpRequest,
        path: RepoPath,
        payload: web::Payload,
        state: web::Data<State>,
        service: Service,
    ) -> HttpResponse {
        let (bin, allowed) = match Self::admit(&req, &state, path, service) {
            Ok(v) => v,
            Err(refusal) => return *refusal,
        };
        let Allowed {
            repo,
            dir,
            user: pusher,
            wiki,
            ..
        } = allowed;
        let receive = service == Service::ReceivePack;
        let before = match (receive && !wiki)
            .then(|| state.git().refs(&dir))
            .transpose()
        {
            Ok(b) => b,
            Err(e) => return internal(e),
        };
        let verb = Verb::of(service);
        let (mut child, mut stdout) =
            match Self::start(Self::serve(&state, &bin, verb, &dir), payload) {
                Ok(v) => v,
                Err(refusal) => return *refusal,
            };
        // As with git: nothing back before speedrun has read the request.
        let mut first = vec![0u8; 64 * 1024];
        let n = match stdout.read(&mut first).await {
            Ok(n) => n,
            Err(e) => return internal(e),
        };
        first.truncate(n);
        if n == 0 {
            // Nothing to say is only right from a speedrun that succeeded.
            match child.wait().await {
                Ok(status) if status.success() => {}
                Ok(status) => {
                    return internal(format!("speedrun serve {} exited {status}", verb.word()))
                }
                Err(e) => return internal(e),
            }
        }
        let state = state.into_inner();
        let after = receive.then_some(move || {
            if let Some(before) = before {
                pushed(&state, &repo, &dir, &before, pusher.as_ref(), &[]);
            }
            tracing::info!(repo = %dir.display(), "speedrun push");
        });
        let rest = Answer::new(
            stdout,
            Some(child),
            after.map(|f| Box::new(f) as Box<dyn FnOnce() + Send>),
        )
        .into_stream();
        let head = futures_util::stream::iter(
            (!first.is_empty()).then(|| Ok::<_, std::io::Error>(web::Bytes::from(first))),
        );
        HttpResponse::Ok()
            .content_type(Verb::content_type())
            .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
            .streaming(head.chain(rest))
    }
}
