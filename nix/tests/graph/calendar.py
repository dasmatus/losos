# A person's calendars over LosOS Cloud's GraphQL, for the scripts that took
# in graph/ask.py.


class Calendars(Graph):
    CALENDAR = "uri name color count readOnly feed { url refresh fetched ok error } published"
    REPORT = "added updated removed skipped leftOut"
    PERSON = "email name status matrix"
    EVENT = f"""id calendar uid summary location description start end zone allDay
      repeat {{ freq interval until count days }} repeats occurrence status
      organizer {{ {PERSON} }} attendees {{ {PERSON} }} alarms call url readOnly etag"""

    ALL = f"{{ calendars {{ calendars {{ {CALENDAR} }} }} }}"
    SUBSCRIBE = f"""mutation($input: CalendarSubscribeInput!) {{
      calendarSubscribe(input: $input) {{ calendar {{ {CALENDAR} }} report {{ {REPORT} }} }} }}"""
    EVENT_REMOVE = "mutation($id: String!) { eventRemove(id: $id) { removed } }"

    def all(self, cookie):
        return self.ask(self.ALL, cookie)["calendars"]

    def events(self, cookie, start, end):
        query = f"""query($from: String!, $to: String!) {{
          events(from: $from, to: $to) {{ events {{ {self.EVENT} }} }} }}"""
        return self.ask(query, cookie, **{"from": start.isoformat(), "to": end.isoformat()})["events"]

    def event_create(self, cookie, event):
        query = f"mutation($input: EventInput!) {{ eventCreate(input: $input) {{ {self.EVENT} }} }}"
        return self.ask(query, cookie, input=event)

    def event_remove(self, cookie, id):
        assert self.ask(self.EVENT_REMOVE, cookie, id=id) == {"removed": id}

    def invite(self, cookie, id):
        """The event as the .ics text its guests are mailed."""
        return self.ask("query($id: String!) { eventInvite(id: $id) }", cookie, id=id)

    def subscribe(self, cookie, **feed):
        return self.ask(self.SUBSCRIBE, cookie, input=feed)

    def refresh(self, cookie, uri):
        query = f"""mutation($uri: String!) {{
          calendarRefresh(uri: $uri) {{ calendar {{ uri }} report {{ {self.REPORT} }} }} }}"""
        return self.ask(query, cookie, uri=uri)["report"]

    def publish(self, cookie, uri):
        query = f"mutation($uri: String!) {{ calendarPublish(uri: $uri) {{ {self.CALENDAR} }} }}"
        return self.ask(query, cookie, uri=uri)

    def unpublish(self, cookie, uri):
        query = "mutation($uri: String!) { calendarUnpublish(uri: $uri) { published } }"
        assert self.ask(query, cookie, uri=uri) == {"published": None}

    def remove(self, cookie, uri):
        query = "mutation($uri: String!) { calendarRemove(uri: $uri) { removed } }"
        assert self.ask(query, cookie, uri=uri) == {"removed": uri}
