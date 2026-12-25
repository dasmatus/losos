use super::super::super::admit::CallId;
use super::super::super::wire::ServerMsg;
use super::*;
use losos_calls_core::lost::Lost;
use losos_calls_core::seat::Seat;
use losos_calls_core::tracks::{Heard, Sent};
use std::time::Duration;
use str0m::change::SdpOffer;
use str0m::format::CodecExtra;
use str0m::media::MediaTime;
use str0m::rtp::{ExtensionValues, SeqNo};
use str0m::Rtc;
use tokio::sync::mpsc;

fn rtc() -> Rtc {
    Rtc::builder()
        .clear_codecs()
        .enable_opus(true, false)
        .enable_vp8(true)
        .build(Instant::now())
}

/// Member 1, whose page has agreed to get member 2's camera.
fn listener(camera: Weak<Track<Mid>>) -> Client {
    let (out, mut said) = mpsc::unbounded_channel();
    let mut client = Client {
        seat: Seat {
            pid: 1,
            call: CallId("a".into()),
        },
        out,
        rtc: rtc(),
        ready: true,
        pending: None,
        sent: Sent::default(),
        heard: Heard::new(false),
        screen: false,
        lost: Lost::default(),
    };
    client.heard.open(camera);
    client.negotiate();
    let Ok(ServerMsg::Offer { sdp }) = said.try_recv() else {
        panic!("no offer");
    };
    let offer = SdpOffer::from_sdp_string(&sdp).unwrap();
    let answer = rtc().sdp_api().accept_offer(offer).unwrap();
    client.answer(&answer.to_sdp_string());
    client
}

#[test]
fn a_member_stays_through_a_burst_of_frames() {
    let mut sender = Sent::default();
    let line = Mid::from("cam");
    let mut client = listener(sender.open(2, line, Kind::Video));
    let params = client.rtc.codec_config().params();
    let params = *params
        .iter()
        .find(|one| one.spec().codec.is_video())
        .unwrap();
    let start = Instant::now();
    for number in 0..2_000_u64 {
        let frame = MediaData {
            mid: line,
            pt: params.pt(),
            rid: None,
            params,
            time: MediaTime::from_90khz(number * 3_000),
            network_time: start + Duration::from_micros(number),
            seq_range: SeqNo::from(number)..=SeqNo::from(number),
            contiguous: true,
            data: vec![0x10, 1, 2, 3].into(),
            ext_vals: ExtensionValues::default(),
            codec_extra: CodecExtra::None,
            last_sender_info: None,
            audio_start_of_talk_spurt: false,
        };
        client.media_out(2, &frame);
        assert!(client.rtc.is_alive(), "dropped at frame {number}");
    }
}
