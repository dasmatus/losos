//! The registry client: small answers read whole, NARs located or streamed.

use std::{sync::Mutex, time::Duration};

use ghcr_cache_core::{Artifact, Challenge, Config, Manifest, Repository};
use reqwest::{header, redirect::Policy, Client, Response, StatusCode};

/// Why the registry could not be asked. Never means "not published".
#[derive(Debug)]
pub(crate) struct Unavailable {
    reason: String,
}

impl Unavailable {
    fn because(reason: &(impl ToString + ?Sized)) -> Unavailable {
        Unavailable {
            reason: reason.to_string(),
        }
    }

    pub(crate) fn reason(&self) -> &str {
        &self.reason
    }
}

impl From<reqwest::Error> for Unavailable {
    fn from(error: reqwest::Error) -> Unavailable {
        Unavailable::because(&format!("{:?}", error.without_url()))
    }
}

/// Where a NAR's bytes come from.
pub(crate) enum NarSource {
    /// A signed address in the registry's storage, open to anyone.
    Storage(String),
    /// The registry's own answer, to be passed on.
    Stream(Response),
    /// The registry no longer has it.
    Gone,
}

/// One repository on the registry, and the token that reads it.
pub(crate) struct Registry {
    repository: Repository,
    following: Client,
    direct: Client,
    answer_timeout: Duration,
    token: Mutex<Option<String>>,
    signing_in: tokio::sync::Mutex<()>,
}

impl Registry {
    pub(crate) fn new(config: &Config) -> reqwest::Result<Registry> {
        let answer_timeout = Duration::from_secs(config.registry_timeout_secs());
        let builder = || {
            Client::builder()
                .user_agent("losos-ghcr-cache")
                .connect_timeout(answer_timeout)
                .read_timeout(answer_timeout * 3)
        };
        Ok(Registry {
            repository: config.registry(),
            following: builder().build()?,
            direct: builder().redirect(Policy::none()).build()?,
            answer_timeout,
            token: Mutex::new(None),
            signing_in: tokio::sync::Mutex::new(()),
        })
    }

    /// Reads what is published for `hash`: its manifest and its narinfo,
    /// never the NAR. None when the registry has nothing by that name.
    pub(crate) async fn artifact(&self, hash: &str) -> Result<Option<Artifact>, Unavailable> {
        let Some(body) = self.small(&self.repository.manifest_url(hash)).await? else {
            return Ok(None);
        };
        let manifest =
            Manifest::parse(&body).ok_or_else(|| Unavailable::because("unreadable manifest"))?;
        let layer = manifest
            .layer(&format!("{hash}.narinfo"))
            .ok_or_else(|| Unavailable::because("the manifest holds no narinfo"))?;
        let Some(body) = self
            .small(&self.repository.blob_url(layer.digest()))
            .await?
        else {
            return Ok(None);
        };
        let narinfo = String::from_utf8(body).map_err(|error| Unavailable::because(&error))?;
        Artifact::from_published(hash, &narinfo, &manifest)
            .map(Some)
            .ok_or_else(|| Unavailable::because("the narinfo names no published NAR"))
    }

    /// Finds the bytes of one NAR. With `redirect`, a registry that keeps
    /// blobs in separate storage answers with an address there.
    pub(crate) async fn nar(&self, digest: &str, redirect: bool) -> Result<NarSource, Unavailable> {
        let client = if redirect {
            &self.direct
        } else {
            &self.following
        };
        let answer = self.get(client, &self.repository.blob_url(digest)).await?;
        if answer.status().is_redirection() {
            return answer
                .headers()
                .get(header::LOCATION)
                .and_then(|location| location.to_str().ok())
                .map(|location| NarSource::Storage(location.to_string()))
                .ok_or_else(|| Unavailable::because("a redirect without an address"));
        }
        Ok(Self::found(answer)?.map_or(NarSource::Gone, NarSource::Stream))
    }

    async fn small(&self, url: &str) -> Result<Option<Vec<u8>>, Unavailable> {
        let read = async {
            match Self::found(self.get(&self.following, url).await?)? {
                Some(answer) => Ok(Some(answer.bytes().await?.to_vec())),
                None => Ok(None),
            }
        };
        tokio::time::timeout(self.answer_timeout, read)
            .await
            .map_err(|_elapsed| Unavailable::because("no answer in time"))?
    }

    /// Only a plain 404 means absent; every other failure is a failure.
    fn found(answer: Response) -> Result<Option<Response>, Unavailable> {
        match answer.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => Ok(Some(answer)),
            status => Err(Unavailable::because(&format!("status {status}"))),
        }
    }

    /// Asks with the token at hand, and once more when it is refused.
    async fn get(&self, client: &Client, url: &str) -> Result<Response, Unavailable> {
        let token = self.remembered_token();
        let answer = Self::ask(client, url, token.as_deref()).await?;
        if answer.status() != StatusCode::UNAUTHORIZED {
            return Ok(answer);
        }
        let fresh = self.sign_in(&answer, token).await?;
        Self::ask(client, url, Some(&fresh)).await
    }

    /// Fetches a token once for all the requests that found `refused` old.
    async fn sign_in(
        &self,
        answer: &Response,
        refused: Option<String>,
    ) -> Result<String, Unavailable> {
        let _turn = self.signing_in.lock().await;
        let current = self.remembered_token();
        if let Some(token) = current.filter(|token| Some(token) != refused.as_ref()) {
            return Ok(token);
        }
        let address = answer
            .headers()
            .get(header::WWW_AUTHENTICATE)
            .and_then(|challenge| challenge.to_str().ok())
            .and_then(Challenge::token_url)
            .ok_or_else(|| Unavailable::because("sign-in refused without a way to sign in"))?;
        let granted = self.following.get(address).send().await?;
        let token = Challenge::token(&granted.error_for_status()?.bytes().await?)
            .ok_or_else(|| Unavailable::because("the sign-in answer holds no token"))?;
        self.remember_token(&token);
        Ok(token)
    }

    async fn ask(client: &Client, url: &str, token: Option<&str>) -> Result<Response, Unavailable> {
        let mut request = client
            .get(url)
            .header(header::ACCEPT, format!("{}, */*", Manifest::media_type()));
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        Ok(request.send().await?)
    }

    fn remembered_token(&self) -> Option<String> {
        self.token
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn remember_token(&self, token: &str) {
        *self
            .token
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(token.to_string());
    }
}
