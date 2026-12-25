# Folders of notes and the knowledge bases made of them, over LosOS Cloud's
# GraphQL, for the scripts that took in graph/ask.py.


class Notes(Graph):
    """The owner's side, at /cloud/api/graphql."""

    NOTE = "id path size mtime etag title aliases tags links { target embed } private"
    VAULT = f"""root name folderId notes {{ {NOTE} }} canvases {{ {NOTE} }}
      files {{ id path mime size }} folders"""
    BASE = "id folderId folder slug title audience created"
    BASES = f"{{ knowledgeBases {{ available sites {{ {BASE} }} }} }}"
    PUBLISH = f"""mutation($input: KnowledgeBaseCreateInput!) {{
      knowledgeBaseCreate(input: $input) {{ {BASE} }} }}"""

    def vault(self, cookie, path):
        query = f"query($path: String!) {{ vault(path: $path) {{ {self.VAULT} }} }}"
        return self.ask(query, cookie, path=path)

    def root(self, cookie, path):
        query = "query($path: String!) { vaultRoot(path: $path) { root } }"
        return self.ask(query, cookie, path=path)["root"]

    def hits(self, cookie, path, words):
        query = """query($path: String!, $q: String!) {
          vaultSearch(path: $path, q: $q) { hits { path line text } } }"""
        return self.ask(query, cookie, path=path, q=words)["hits"]

    def bases(self, cookie):
        return self.ask(self.BASES, cookie)

    def publish(self, cookie, path, title):
        base = {"path": path, "title": title, "audience": "anyone"}
        return self.ask(self.PUBLISH, cookie, input=base)

    def show_to(self, cookie, id, audience):
        query = f"""mutation($id: Int!, $input: KnowledgeBaseUpdateInput!) {{
          knowledgeBaseUpdate(id: $id, input: $input) {{ {self.BASE} }} }}"""
        return self.ask(query, cookie, id=id, input={"audience": audience})


class Sites(Graph):
    """A reader's side, at /kb/api/graphql, open to people not signed in."""

    ALL = """query($q: String) { sites(q: $q) {
      sites { slug title audience notes updated mine } hits { slug site path line text } } }"""
    SITE = f"""query($slug: String!) {{
      site(slug: $slug) {{ slug title audience vault {{ {Notes.VAULT} }} }} }}"""

    def all(self, words):
        return self.ask(self.ALL, q=words)

    def site(self, slug, cookie=None):
        return self.ask(self.SITE, cookie, slug=slug)

    def refused(self, slug, cookie=None, args=""):
        """The status a site is refused with."""
        return self.refusal(self.SITE, cookie, args, slug=slug)["status"]
