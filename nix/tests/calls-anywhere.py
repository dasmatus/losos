import urllib.parse

FILMING = False


def wordless(actions):
    """The names of a notification's actions, each an icon with no text."""
    names = []
    for one in actions.all():
        assert one.inner_text().strip() == "", one.inner_text()
        assert one.locator("svg").count() == 1, one.inner_html()
        names.append(one.get_attribute("aria-label"))
    return names


def eva_calls(kind):
    her.get_by_role("button", name=kind).click()
    her.locator("[data-call-view]").wait_for()


def answered_frame(page):
    """The document the answered call runs in, once it has its address."""
    page.locator("[data-answer-frame]").wait_for()
    for _ in range(60):
        for one in page.frames:
            if "/chat/answer.html" in one.url:
                return one
        # Playwright hears of the frame's address only inside its own calls.
        page.wait_for_timeout(1000)
    stuck("matus", page)
    raise Exception(f"no answer page among {[one.url for one in page.frames]}")


def hung_up(page):
    page.locator("[data-call-view]").wait_for(state="detached", timeout=60000)


with subtest("Eva and Matus have a direct chat"):
    owner = person("matus")
    her = person("eva")
    owner.get_by_role("button", name="Message someone").first.click()
    owner.get_by_role("textbox", name="Name or @name:server").fill("eva")
    owner.get_by_role("dialog").get_by_role("button", name=re.compile("Eva")).first.click()
    composer = owner.get_by_role("textbox", name="Message Eva")
    composer.wait_for()
    composer.fill("Call me when you have the numbers.")
    owner.keyboard.press("Enter")
    room_button(her, "Matus").click()
    her.get_by_role("button", name="Join", exact=True).click()
    her.get_by_role("log").get_by_text("Call me when you have the numbers.").wait_for()
    her.get_by_role("button", name="Video call").wait_for()

with subtest("a call rings in LosOS Cloud and is answered there"):
    for name in ["Holiday plan.md", "Numbers for March.csv", "Shopping list.txt"]:
        file = f"https://{HOST}/remote.php/webdav/{urllib.parse.quote(name)}"
        code = curl(f"-o /dev/null -w '%{{http_code}}' -u 'matus:{PASSWORDS['matus']}' -X PUT -d test '{file}'")
        assert code.strip() == "201", (name, code)
    owner.goto(f"https://{HOST}/cloud/files")
    owner.get_by_text("Holiday plan").first.wait_for()
    time.sleep(10)
    eva_calls("Video call")
    ring = owner.locator("[data-ringing]")
    if BEFORE:
        time.sleep(20)
        assert ring.count() == 0
        shot(owner, "cloud-ringing")
        shot(owner, "cloud-answered")
    else:
        try:
            ring.wait_for()
        except Exception:
            stuck("matus", owner)
            stuck("eva", her)
            print(box.execute("journalctl -u losos-calls --no-pager | tail -n 40")[1])
            raise
        assert "Eva" in ring.text_content(), ring.text_content()
        assert wordless(ring.get_by_role("button")) == ["Decline", "Answer without video", "Answer"]
        shot(owner, "cloud-ringing")
        ring.get_by_role("button", name="Answer", exact=True).click()
        frame = answered_frame(owner)
        try:
            frame.locator("[data-call-view]").wait_for()
        except Exception:
            stuck("matus", owner)
            print(frame.locator("body").inner_text()[:2000])
            raise
        live(frame, 1)
        live(her, 1)
        shot(owner, "cloud-answered")
        frame.get_by_role("button", name="Leave the call").click()
        owner.locator("[data-answer-frame]").wait_for(state="detached", timeout=30000)
        assert owner.url.startswith(f"https://{HOST}/cloud/files"), owner.url
    if her.locator("[data-call-view]").count() and BEFORE:
        her.get_by_role("button", name="Leave the call").click()
    hung_up(her)

if not BEFORE:
    with subtest("an open chat tab lets go for the call and comes back after it"):
        tab = owner.context.new_page()
        tab.goto(f"https://{HOST}/chat/")
        tab.get_by_role("heading", name="Conversations").wait_for(timeout=90000)
        time.sleep(5)
        eva_calls("Voice call")
        ring = owner.locator("[data-ringing]")
        ring.wait_for()
        ring.get_by_role("button", name="Answer", exact=True).click()
        tab.locator("[data-ringing]").wait_for(state="detached", timeout=60000)
        frame = owner.frame_locator("[data-answer-frame]")
        frame.locator("[data-call-view]").wait_for()
        until_js(her, "document.querySelectorAll('[data-call-view] [data-pid]').length === 2")
        her.get_by_role("button", name="Leave the call").click()
        owner.locator("[data-answer-frame]").wait_for(state="detached", timeout=60000)
        tab.get_by_role("heading", name="Conversations").wait_for(timeout=90000)
        room_button(tab, "Eva").click()
        tab.get_by_role("textbox", name="Message Eva").fill("Got it, thanks!")
        tab.keyboard.press("Enter")
        her.get_by_role("log").get_by_text("Got it, thanks!").wait_for()
        tab.close()

with subtest("on a settings page he declines, and Eva's call ends"):
    owner.goto(f"https://{HOST}/settings/account")
    owner.get_by_test_id("account-name").wait_for()
    time.sleep(10)
    if BEFORE:
        shot(owner, "settings-ringing")
    else:
        eva_calls("Voice call")
        ring = owner.locator("[data-ringing]")
        ring.wait_for()
        assert wordless(ring.get_by_role("button")) == ["Decline", "Answer"]
        shot(owner, "settings-ringing")
        ring.get_by_role("button", name="Decline").click()
        ring.wait_for(state="detached")
        hung_up(her)

with subtest("under the bell: the missed call, and not his own saved profile"):
    owner.get_by_test_id("account-name").fill("Matus T")
    owner.get_by_test_id("account-details-save").click()
    owner.locator("[data-toast]").wait_for()
    eva_calls("Video call")
    if not BEFORE:
        owner.locator("[data-ringing]").wait_for()
    time.sleep(3)
    her.get_by_role("button", name="Leave the call").click()
    hung_up(her)
    time.sleep(8)
    owner.get_by_test_id("notification-bell").click()
    panel = owner.get_by_test_id("notification-panel")
    panel.wait_for()
    if not BEFORE:
        missed = panel.locator("[data-notification-entry]")
        assert missed.count() == 1, panel.inner_text()
        assert "Missed call" in missed.inner_text(), missed.inner_text()
        assert wordless(missed.locator("[data-notification-action]")) == ["Video call", "Reply"]
    shot(owner, "bell")
    owner.keyboard.press("Escape")

with subtest("an error's way to the handbook is an icon"):
    owner.goto(f"https://{HOST}/settings/network")
    owner.get_by_label("This box is called").fill("fishbox")
    owner.get_by_role("button", name="Apply", exact=True).click()
    failed = owner.locator("[data-toast][data-tone=error]")
    failed.wait_for(timeout=120000)
    if not BEFORE:
        assert wordless(failed.locator("[data-notification-action]")) == ["What to do"]
    failed.hover()
    owner.screenshot(path=f"{SHOTS}/toast.png")

with subtest("the pages broke no rule of their policy"):
    assert problems == [], problems

for b in browsers.values():
    b.close()
pw.stop()
