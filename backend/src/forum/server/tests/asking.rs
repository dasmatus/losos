use super::*;

/// One GraphQL request as `who` sends it, and its status and answer.
pub(super) async fn sent(r: &Rig, who: Option<&str>, req: test::TestRequest) -> (u16, Value) {
    let app = app!(r);
    let req = match who {
        Some(who) => as_person(req, who),
        None => req,
    };
    let res = test::call_service(&app, req.to_request()).await;
    let status = res.status().as_u16();
    (status, test::read_body_json(res).await)
}

pub(super) fn posted(query: &str, variables: &Value) -> test::TestRequest {
    test::TestRequest::post()
        .uri("/api/forum/graphql")
        .set_json(json!({ "query": query, "variables": variables }))
}

/// The answer to a query, `data` and `errors` as they came.
pub(super) async fn ask(r: &Rig, who: Option<&str>, query: &str, variables: Value) -> Value {
    let (status, answer) = sent(r, who, posted(query, &variables)).await;
    assert_eq!(status, 200, "{answer}");
    answer
}

/// The status a refused field carries.
pub(super) fn refused(answer: &Value) -> &Value {
    &answer["errors"][0]["extensions"]["status"]
}
