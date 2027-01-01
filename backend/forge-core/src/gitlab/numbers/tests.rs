use super::Numbers;

#[test]
fn issues_and_merge_requests_never_share_a_number() {
    for (issue, request, asked, number) in [
        (Some(340), Some(12), 12, 1012),
        (Some(3), Some(4898), 12, 10012),
        (Some(9), Some(9), 9, 19),
        (Some(10), Some(1), 1, 101),
        (None, Some(12), 12, 12),
        (Some(5), None, 1, 1),
    ] {
        let numbers = Numbers::after(issue, request);
        assert_eq!(
            numbers.merge_request(asked),
            number,
            "{issue:?} {request:?}"
        );
    }
}
