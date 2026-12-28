# Mesh CI over lososd's GraphQL API, as the administrator: a request as a
# shell command to wait on, and one asked at once.
import shlex

RUN = """query($id: Int!) {
  ciRunRead(id: $id) { state jobs { id name state runner placement } artifacts { job name } }
}"""
RUNS = "query($repo: String) { ciRuns(owner: \"juraj\", repo: $repo) { runs { id } } }"
LOG = "query($id: Int!) { ciJobLog(id: $id) { text } }"
START = "mutation($input: CiDispatchInput!) { ciDispatch(input: $input) { id } }"


def asking(query, **variables):
    body = json.dumps({"query": query, "variables": variables})
    return (
        "curl -fsS -H \"Authorization: Bearer $(" + ADMIN_TOKEN + ")\""
        f" -H 'Content-Type: application/json' -d {shlex.quote(body)}"
        " 127.0.0.1:8082/api/graphql"
    )


def ask(b, query, **variables):
    answer = json.loads(b.succeed(asking(query, **variables)))
    assert "errors" not in answer, answer
    (value,) = answer["data"].values()
    return value


def start(b, workflow):
    workflow = f".github/workflows/{workflow}.yml"
    return ask(b, START, input={"owner": "juraj", "repo": "salmon-linux", "workflow": workflow})["id"]


def log_of(b, job_id):
    return ask(b, LOG, id=job_id)["text"]
