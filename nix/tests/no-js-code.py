# The steps of nix/tests/no-js-code.nix, after nix/tests/login-box.py.
WANTED = "/basic/settings/security"


class FormBox(Box):  # noqa: F821
    """A box signed in to with forms alone, as a browser without JavaScript."""

    def post(self, path, cookie="", **fields):
        """The answer's code, where it sends the browser, and the cookie."""
        data = " ".join(f"--data-urlencode '{name}={value}'" for name, value in fields.items())
        out = self.laptop.succeed(
            f"curl -sk -D /tmp/head -o /dev/null -w '%{{http_code}} %{{redirect_url}}' "
            f"-H 'Origin: https://{self.address}' -H 'Cookie: {cookie}' {data} "
            f"https://{self.address}{path}"
        )
        code, _, there = out.partition(" ")
        found = re.search(  # noqa: F821
            r"(?im)^set-cookie: (losos_session=[^;]+)", self.laptop.succeed("cat /tmp/head")
        )
        there = there.removeprefix(f"https://{self.address}")
        return int(code), there, found.group(1) if found else cookie

    def signs_in(self, name, password, secret):
        """The password leads to the code form, and the code to the page."""
        code, there, cookie = self.post("/basic/sign-in", username=name, password=password, next=WANTED)
        assert (code, there) == (303, f"/basic/sign-in?step=code&next={WANTED}"), (code, there)
        assert not self.opens(cookie), f"{name}'s password alone opened the box"
        code, _, _ = self.post("/basic/sign-in/code", cookie, code="12345", next=WANTED)
        assert code == 400, code
        code, there, cookie = self.post(
            "/basic/sign-in/code", cookie, code=self.code(secret), next=WANTED
        )
        assert (code, there) == (303, WANTED), (code, there)
        assert self.opens(cookie), name

    def pictures(self):
        """Eva after her password, and the page she was sent to before."""
        fields = [("username", "eva"), ("password", EVAS)]  # noqa: F821
        steps = [
            step
            for field, text in fields
            for step in ({"click": {"selector": f"#{field}"}}, {"type": text})
        ]
        shots = [
            {
                "name": "code",
                "path": f"/basic/sign-in?next={WANTED}",
                "waitFor": {"selector": "#username"},
                "steps": [*steps, {"press": "Enter"}, {"waitFor": {"selector": "#code"}}],
            },
            {"name": "passkey", "path": f"/basic/sign-in?step=passkey&next={WANTED}"},
        ]
        plan = json.dumps({"width": 1280, "height": 800, "script": False, "shots": shots})  # noqa: F821
        self.laptop.succeed(f"cat > /tmp/plan.json << 'PLAN'\n{plan}\nPLAN")
        self.laptop.succeed(
            f"losos-capture --base https://{self.address} --plan /tmp/plan.json --out /tmp/screens",
            timeout=2400,
        )
        self.laptop.copy_from_machine("/tmp/screens", "")


start_all()
laptop.wait_for_unit("multi-user.target")
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
form = FormBox(box, laptop, "192.168.1.1")

with subtest("a box with two people, an authenticator app each"):
    form.claim()

with subtest("without JavaScript the password leads to the app's code, and the code in"):
    form.signs_in("matus", PASSWORD, form.apps[0])  # noqa: F821
    form.signs_in("eva", EVAS, form.apps[1])  # noqa: F821

with subtest("a browser with JavaScript off shows the code form"):
    form.pictures()
