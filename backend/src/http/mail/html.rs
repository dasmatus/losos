//! A message's HTML, under a policy of its own.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// A message's HTML, under a policy of its own.
pub(in crate::http) struct MailHtml;

impl MailHtml {
    /// The policy a message's HTML is shown under, by lososd and by nginx's
    /// header map alike (`modules/containers.nix`, the `mailFrame` arm).
    // A sandbox with no scripts and no same origin, inline style, and nothing
    // loaded from anywhere, so a remote picture cannot tell the sender the
    // message was read. `allow-popups` lets links open in a new tab.
    fn frame_csp() -> &'static str {
        "sandbox allow-popups allow-popups-to-escape-sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'"
    }

    /// [`Self::frame_csp`] for a message whose pictures stay hidden: no picture
    /// of any kind loads, in an `<img>` or in its CSS (`crate::pictures`).
    fn frame_csp_no_pictures() -> &'static str {
        "sandbox allow-popups allow-popups-to-escape-sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src 'none'; font-src data:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'"
    }

    /// Drawn where a hidden picture would be, so the layout keeps its holes
    /// instead of broken-image icons.
    fn hidden_picture_style() -> &'static str {
        "<style>img{color:transparent;background:repeating-linear-gradient(45deg,#8881 0 8px,#8882 8px 16px);min-width:24px;min-height:24px}</style>"
    }

    /// `GET /api/mail/messages/{id}/html`: the message's HTML, as a document
    /// of its own under [`Self::frame_csp`], for the page's sandboxed frame.
    pub(in crate::http) async fn get_mail_html(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages/html", false, |who| {
            match MailPerson::mail_person(&api, who)
                .and_then(|p| MailPerson::not_held(&api, p, &path))
                .map(|p| api.mail.html(p, &path))
            {
                Ok(Ok(html)) => {
                    // `?pictures=1` once the person chose to see them; hidden
                    // otherwise, whatever the message says.
                    let shown = Asked::query_map(&req)
                        .get("pictures")
                        .is_some_and(|v| v == "1");
                    let (csp, html) = if shown {
                        (Self::frame_csp(), html)
                    } else {
                        (
                            Self::frame_csp_no_pictures(),
                            format!("{}{html}", Self::hidden_picture_style()),
                        )
                    };
                    HttpResponse::Ok()
                        .content_type("text/html; charset=utf-8")
                        .insert_header(("Content-Security-Policy", csp))
                        .insert_header(("X-Content-Type-Options", "nosniff"))
                        .insert_header(("Referrer-Policy", "no-referrer"))
                        .insert_header(("Cache-Control", "private, no-store"))
                        .body(html)
                }
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }
}
