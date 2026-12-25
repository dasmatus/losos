//! What a machine action's body may hold: one fixed shape per route, read
//! by actix's typed extractor and capped in size.

use super::super::err;
use crate::market::Op;
use actix_web::error::InternalError;
use actix_web::http::StatusCode;
use actix_web::web;
use serde::Deserialize;

/// The most bytes a body may carry: a first-boot script (16 KiB), escaped.
#[repr(u32)]
enum Body {
    MostBytes = 65536,
}

/// The limits the machine routes share.
pub(in crate::http) struct Bodies;

impl Bodies {
    /// Capped, and refused with the reason.
    pub(in crate::http) fn config() -> web::JsonConfig {
        web::JsonConfig::default()
            .limit(Body::MostBytes as usize)
            .error_handler(|why, _| {
                let answer = err(StatusCode::BAD_REQUEST, &format!("the request body: {why}"));
                InternalError::from_response(why, answer).into()
            })
    }
}

/// `POST /api/vms/orders`.
#[derive(Deserialize)]
pub(in crate::http) struct NewOrder {
    listing_id: String,
    quantity: u64,
    image: String,
    name: String,
    #[serde(default)]
    user_data: Option<String>,
}

impl From<NewOrder> for Op {
    fn from(order: NewOrder) -> Self {
        Op::VmOrder {
            listing_id: order.listing_id,
            quantity: order.quantity,
            image: order.image,
            name: order.name,
            user_data: order.user_data.filter(|text| !text.trim().is_empty()),
        }
    }
}

/// `POST /api/vms/listings`.
#[derive(Deserialize)]
pub(in crate::http) struct NewListing {
    unit_price: u64,
    capacity: u64,
}

impl From<NewListing> for Op {
    fn from(listing: NewListing) -> Self {
        Op::List {
            kind: "vm".to_string(),
            unit_price: listing.unit_price,
            capacity: listing.capacity,
        }
    }
}

/// `POST /api/vms/listings/close`.
#[derive(Deserialize)]
pub(in crate::http) struct CloseListing {
    listing_id: String,
}

impl From<CloseListing> for Op {
    fn from(listing: CloseListing) -> Self {
        Op::Close {
            listing_id: listing.listing_id,
        }
    }
}

/// `POST /api/vms/images/remove`.
#[derive(Deserialize)]
pub(in crate::http) struct RemoveImage {
    upload_id: String,
}

impl From<RemoveImage> for Op {
    fn from(image: RemoveImage) -> Self {
        Op::VmRemove {
            upload_id: image.upload_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Bodies, NewOrder};
    use crate::market::Op;
    use actix_web::{test as call, web, App};

    /// The answer to one order: its first-boot script, or the refusal.
    async fn order(body: String) -> (u16, String) {
        let echo = |order: web::Json<NewOrder>| async move {
            match Op::from(order.into_inner()) {
                Op::VmOrder { user_data, .. } => format!("{user_data:?}"),
                other => format!("{other:?}"),
            }
        };
        let app = call::init_service(
            App::new().service(
                web::resource("/api/vms/orders")
                    .app_data(Bodies::config())
                    .route(web::post().to(echo)),
            ),
        )
        .await;
        let req = call::TestRequest::post()
            .uri("/api/vms/orders")
            .insert_header(("content-type", "application/json"))
            .set_payload(body)
            .to_request();
        let answer = call::call_service(&app, req).await;
        let status = answer.status().as_u16();
        let text = call::read_body(answer).await.to_vec();
        (status, String::from_utf8(text).unwrap())
    }

    fn with_script(script: &str) -> String {
        serde_json::json!({
            "listing_id": "a", "quantity": 1, "image": "debian-13",
            "name": "web", "user_data": script,
        })
        .to_string()
    }

    #[actix_web::test]
    async fn a_machine_order_is_read_strictly() {
        let blank = order(with_script("  ")).await;
        assert_eq!(blank, (200, "None".to_string()));
        let longest = "\"".repeat(losos_market_core::Size::UserData.value());
        assert_eq!(order(with_script(&longest)).await.0, 200);
        for wrong in [
            "[]".to_string(),
            "not json".to_string(),
            r#"{"listing_id":"a","quantity":"1","image":"b","name":"c"}"#.to_string(),
            r#"{"listing_id":"a","quantity":1,"image":"b"}"#.to_string(),
            with_script(&"x".repeat(70_000)),
        ] {
            let (status, text) = order(wrong).await;
            assert_eq!(status, 400, "{text}");
            assert!(text.contains("the request body: "), "{text}");
        }
    }
}
