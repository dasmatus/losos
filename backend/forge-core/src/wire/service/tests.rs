use super::*;

#[test]
fn services_are_the_two_smart_ones() {
    assert_eq!(Service::parse("git-upload-pack"), Some(Service::UploadPack));
    assert_eq!(
        Service::parse("git-receive-pack"),
        Some(Service::ReceivePack)
    );
    assert_eq!(Service::parse("git-upload-archive"), None);
    assert_eq!(Service::parse("upload-pack"), None);
    assert_eq!(Service::UploadPack.needs(), Permission::Read);
    assert_eq!(Service::ReceivePack.needs(), Permission::Write);
}

#[test]
fn content_types_and_the_first_line_name_the_service() {
    let push = Service::ReceivePack;
    assert_eq!(
        push.request_type(),
        "application/x-git-receive-pack-request"
    );
    assert_eq!(push.result_type(), "application/x-git-receive-pack-result");
    assert_eq!(
        push.advertisement_type(),
        "application/x-git-receive-pack-advertisement"
    );
    assert_eq!(
        Service::UploadPack.announced(None),
        b"001e# service=git-upload-pack\n0000"
    );
    let modern = Service::UploadPack.announced(Some("version=2"));
    assert_eq!(modern.len(), 0);
}
