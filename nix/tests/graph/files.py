# What is in a folder over LosOS Cloud's GraphQL, for the scripts that took
# in graph/ask.py. The home folder is the empty path.


class Files(Graph):
    FOLDER = "query($path: String!) { folder(path: $path) { entries { id name } } }"

    def entries(self, folder="", cookie=None):
        return self.ask(self.FOLDER, cookie, path=folder)["entries"]

    def names(self, folder="", cookie=None):
        return [e["name"] for e in self.entries(folder, cookie)]

    def id(self, name, folder="", cookie=None):
        return next(e["id"] for e in self.entries(folder, cookie) if e["name"] == name)
