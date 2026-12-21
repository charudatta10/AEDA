"""Optional release smoke test with installed Chrome and Playwright."""
import subprocess
from playwright.sync_api import sync_playwright

server = subprocess.Popen(["target/release/aeda.exe", "gui"], stdout=subprocess.PIPE, text=True)
try:
    url = server.stdout.readline().strip()
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel="chrome", headless=True)
        page = browser.new_page()
        page.on("pageerror", lambda error: print(error))
        page.set_default_timeout(6000)
        page.goto(url)
        page.wait_for_selector("output:text('Checks passed')")
        page.locator("#grid").click(position={"x": 60, "y": 60})
        page.wait_for_selector("output:text('Edited')")
        page.click("#undo")
        page.click("#hdl")
        page.frame_locator("iframe").get_by_text("a=1 b=1 carry=1 sum=0", exact=False).wait_for()
        page.select_option("#format", "fabric.bin")
        with page.expect_download() as event:
            page.click("#download")
        assert len(event.value.path().read_bytes()) == 96
        browser.close()
finally:
    server.terminate()
    server.wait()
