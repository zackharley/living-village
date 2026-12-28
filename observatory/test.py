"""Offline UI smoke test. Requires Python Playwright and Chromium."""
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as p:
    browser = p.chromium.launch(executable_path="/usr/bin/chromium", args=["--no-sandbox"])
    page = browser.new_page()
    page.set_default_timeout(3500)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(Path("Observatory.html").read_text())
    for width in [1280, 375]:
        page.set_viewport_size({"width": width, "height": 850})
        for i in range(5):
            page.locator("nav button").nth(i).click()
            if i == 1:
                page.select_option("#who", "22")
                page.select_option("#day", "181")
                page.fill("#q", "stall")
                assert "Peter 22" in page.inner_text("#list")
                page.select_option("#supply", "buffer")
                assert "0 turns" in page.inner_text("#list")
                page.select_option("#seed", "7")
            if i == 2:
                page.select_option("#pick", "7")
                assert page.locator("#results tr").count() == 13
            if i == 3:
                page.frame_locator("iframe").locator("#person").select_option("2")
            if i == 4:
                assert page.locator("a[download]").count() > 10
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), (width,i)
    assert not errors, errors
    browser.close()
