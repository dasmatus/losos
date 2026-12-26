//! What a machine action's body may hold: one fixed shape per route, read
//! by actix's typed extractor and capped in size.

use crate::http::reply::Reply;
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
                let answer =
                    Reply::err(StatusCode::BAD_REQUEST, &format!("the request body: {why}"));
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
mod tests;
