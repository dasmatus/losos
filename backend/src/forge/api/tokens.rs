//! The access tokens of the box's accounts.

use super::{need_admin, need_person, need_scope, Answer};
use crate::forge::db::User;
use crate::forge::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::accounts::{AccountViews, NewToken};
use serde_json::Value;
use std::future::ready;

/// The routes that list, make and delete tokens.
pub(super) struct Tokens;

impl Tokens {
    /// Tokens of the caller, and the administrator's for anyone.
    pub(super) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope
            .route(
                "/user/tokens",
                web::get().to(|req, state| ready(Self::mine(&req, &state))),
            )
            .route(
                "/user/tokens",
                web::post().to(|req, body, state| ready(Self::create(&req, &body, &state))),
            )
            .route(
                "/user/tokens/{id}",
                web::delete().to(|req, path, state| ready(Self::delete(&req, &path, &state))),
            )
            .route(
                "/admin/users/{login}/tokens",
                web::post().to(|req, path, body, state| {
                    ready(Self::create_for(&req, &path, &body, &state))
                }),
            )
            .route(
                "/admin/users/{login}/tokens/{name}",
                web::delete().to(|req, path, state| ready(Self::delete_of(&req, &path, &state))),
            )
    }

    fn mine(req: &HttpRequest, state: &web::Data<State>) -> Answer {
        let c = server::caller(req, state)?;
        let u = need_person(&c)?;
        need_scope(&c, "user", false)?;
        let list: Vec<Value> = state
            .store()
            .tokens(u.id())?
            .iter()
            .map(AccountViews::token)
            .collect();
        Ok(HttpResponse::Ok().json(list))
    }

    fn create(req: &HttpRequest, body: &web::Json<NewToken>, state: &web::Data<State>) -> Answer {
        let c = server::caller(req, state)?;
        let u = need_person(&c)?.clone();
        c.need_sign_in()?;
        Self::mint(state, &u, body)
    }

    fn delete(req: &HttpRequest, path: &web::Path<String>, state: &web::Data<State>) -> Answer {
        let c = server::caller(req, state)?;
        let u = need_person(&c)?;
        need_scope(&c, "user", true)?;
        if state.store().delete_token(u.id(), path)? {
            Ok(HttpResponse::NoContent().finish())
        } else {
            Err(Fail::not_found("token"))
        }
    }

    fn create_for(
        req: &HttpRequest,
        path: &web::Path<String>,
        body: &web::Json<NewToken>,
        state: &web::Data<State>,
    ) -> Answer {
        let c = server::caller(req, state)?;
        need_admin(&c)?;
        let u = state
            .store()
            .user(path)?
            .ok_or_else(|| Fail::not_found("account"))?;
        Self::mint(state, &u, body)
    }

    fn delete_of(
        req: &HttpRequest,
        path: &web::Path<(String, String)>,
        state: &web::Data<State>,
    ) -> Answer {
        let c = server::caller(req, state)?;
        need_admin(&c)?;
        let u = state
            .store()
            .user(&path.0)?
            .ok_or_else(|| Fail::not_found("account"))?;
        if state.store().delete_token(u.id(), &path.1)? {
            Ok(HttpResponse::NoContent().finish())
        } else {
            Err(Fail::not_found("token"))
        }
    }

    fn mint(state: &State, user: &User, body: &NewToken) -> Answer {
        let (name, scopes) = body.checked()?;
        if body.replace() {
            state.store().delete_token(user.id(), name)?;
        }
        let (token, value) = state.store().create_token(user.id(), name, &scopes)?;
        Ok(HttpResponse::Created().json(AccountViews::minted(&token, &value)))
    }
}
