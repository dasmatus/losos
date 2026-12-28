def ask_calls(query, cookie=None, data=None, extra="", token=None):
    """Ask the calls' GraphQL API: the status, and its JSON when it has any."""
    asked = {"query": query, "variables": {"input": data} if data else {}}
    code, body = call("/calls/api/graphql", cookie, method="POST", data=asked, token=token, extra=extra)
    return code, json.loads(body) if body.startswith("{") else body


def start_call(cookie, data, extra=""):
    query = "mutation($input: StartCallInput!) { startCall(input: $input) { call created } }"
    return ask_calls(query, cookie, data, extra)


def calls_ready(cookie):
    """Whether the box says it has calls. The admin page answers without them."""
    return ask_calls("{ calls { ready } }", cookie) == (200, {"data": {"calls": {"ready": True}}})


def refusal_of(said):
    """The code and the status of an answer's first error."""
    error = said["errors"][0]
    return error["message"], error["extensions"]["status"]


def check_endpoint(cookie, data):
    """What the endpoint takes, and that the old route starts nothing."""
    code, body = call("/calls/api/graphql?query=%7Bcalls%7Bready%7D%7D", cookie)
    assert (code, json.loads(body)) == (200, {"data": {"calls": {"ready": True}}}), (code, body)
    # What a form on another site can send is not taken.
    code, body = call("/calls/api/graphql", cookie, method="POST",
                      extra="-H 'Content-Type: text/plain' -d '{}'")
    assert code == 415, (code, body)
    code, body = call("/calls/api/calls", cookie, method="POST", data=data)
    assert code == 404, (code, body)
