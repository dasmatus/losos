# A person's contacts over LosOS Cloud's GraphQL, for the scripts that took
# in graph/ask.py.


class Contacts(Graph):
    CONTACT = """id name n { family given additional prefix suffix } nickname org title
      emails { value label } phones { value label } urls { value label }
      addresses { street locality region code country label }
      tags birthday note matrix mesh uid book photo updated"""
    # What a contact has that no save writes.
    KEPT = ("id", "book", "photo", "updated")

    ALL = f"{{ contacts {{ contacts {{ {CONTACT} }} }} }}"
    ONE = f"query($id: String!) {{ contact(id: $id) {{ {CONTACT} }} }}"

    def all(self, cookie):
        return self.ask(self.ALL, cookie)

    def one(self, cookie, id):
        return self.ask(self.ONE, cookie, id=id)

    def create(self, cookie, **contact):
        query = f"mutation($input: ContactInput!) {{ contactCreate(input: $input) {{ {self.CONTACT} }} }}"
        return self.ask(query, cookie, input=contact)

    def update(self, cookie, contact):
        """Saves a contact as it was read, with the changes made to it."""
        query = f"""mutation($id: String!, $input: ContactInput!) {{
          contactUpdate(id: $id, input: $input) {{ {self.CONTACT} }} }}"""
        fields = {k: v for k, v in contact.items() if k not in self.KEPT and v is not None}
        return self.ask(query, cookie, id=contact["id"], input=fields)

    def remove(self, cookie, id):
        query = "mutation($id: String!) { contactRemove(id: $id) { removed } }"
        assert self.ask(query, cookie, id=id) == {"removed": id}

    def tags(self, change):
        """A change to a contact's tags: `Add`, `Set` or `Remove`."""
        return f"""mutation($id: String!, $input: ContactTagsInput!) {{
          contactTags{change}(id: $id, input: $input) {{ {self.CONTACT} }} }}"""

    def tagged(self, cookie, change, id, tags):
        return self.ask(self.tags(change), cookie, id=id, input={"tags": tags})
