# People's photos over LosOS Cloud's GraphQL, for nix/tests/cloud-photos.nix,
# which takes in graph/ask.py first. It asks on LosOS Cloud's own socket, so
# it names the person in the header nginx would set.


class Photos(Graph):
    ALL = """{ photos {
      photos { id path name mime mtime size etag people taken camera lens lat lon width height }
      people { id name photos face }
      index { total done faces last } } }"""
    ONE = """query($id: Int!) { photo(id: $id) { id indexed
      summary { taken camera lens exposure aperture iso focal lat lon altitude width height }
      fields { group name value } faces { id x y w h person name } } }"""
    NAME = """mutation($id: Int!, $input: PhotoPersonNameInput!) {
      photoPersonName(id: $id, input: $input) { id } }"""

    def of(self, who="notshared"):
        return self.ask(self.ALL, args=self.person(who))

    def one(self, id):
        return self.ask(self.ONE, args=self.person("notshared"), id=id)

    def name(self, person, name):
        """Names a person, and says which one they are afterwards."""
        return self.ask(self.NAME, args=self.person("notshared"), id=person, input={"name": name})["id"]

    def refused(self, query, who="notshared", **variables):
        """The status the query's field is refused with."""
        return self.refusal(query, args=self.person(who), **variables)["status"]

    def person(self, who):
        return f"-H 'X-Losos-Cloud-User: {who}'"
