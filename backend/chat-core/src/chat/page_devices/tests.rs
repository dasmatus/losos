use super::super::scripted::Scripted;
use super::{DeviceList, Owner, PageDevices};
use alloc::string::String;
use serde_json::json;

fn device(user_id: &str, device_id: &str) -> Owner {
    Owner::new(user_id.into(), device_id.into())
}

#[test]
fn a_list_on_disk_reads_back_and_no_list_holds_everything() {
    let mut list = DeviceList::default();
    assert!(list.insert(&device("@eva:b", "D2")));
    assert!(list.insert(&device("@eva:b", "D1")));
    assert!(!list.insert(&device("@eva:b", "D1")));
    let kept = serde_json::to_string(&list).unwrap();
    assert_eq!(kept, r#"["@eva:b\nD1","@eva:b\nD2"]"#);
    let read = PageDevices::Listed(serde_json::from_str(&kept).unwrap());
    assert!(read.holds(&device("@eva:b", "D1")));
    assert!(!read.holds(&device("@eva:b", "D3")));
    assert!(PageDevices::NotListed.holds(&device("@eva:b", "D3")));
}

#[test]
fn someone_without_an_account_has_no_devices_and_a_failure_is_one() {
    let names = || ["eva", "jan"].into_iter().map(String::from);
    let hs = Scripted::always(json!({ "devices": [{ "device_id": "D1" }, {}] }));
    let list = hs.service().devices_of_all(names()).unwrap();
    let kept = serde_json::to_value(&list).unwrap();
    let both = json!(["@eva:mattbox.local\nD1", "@jan:mattbox.local\nD1"]);
    assert_eq!(kept, both);
    let none = Scripted::refusing(403, "M_FORBIDDEN");
    let list = none.service().devices_of_all(names()).unwrap();
    assert_eq!(list, DeviceList::default());
    let down = Scripted::refusing(502, "M_UNKNOWN");
    assert!(down.service().devices_of_all(names()).is_err());
}
