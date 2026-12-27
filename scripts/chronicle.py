"""Smoke test for village chronicle 7 7."""
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
    page=browser.new_page(viewport={'width':1200,'height':840})
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_content(Path(sys.argv[1]).read_text())
    assert not errors,errors
    print(page.inner_text('main')[:1150])
    assert 'William witnessed' in page.inner_text('main')
    page.select_option('#person','2')
    page.locator('[data-id="65"] summary').click()
    page.wait_for_selector('[data-id="65"] div p')
    assert 'William witnessed' in page.inner_text('[data-id="65"] div')
    for width in (1200,375):
        page.set_viewport_size({'width':width,'height':840})
        for i in range(5):
            page.select_option('#branch',str(i))
            for mode in range(3):
                page.select_option('#mode',index=mode)
                assert page.evaluate('document.body.scrollWidth<=innerWidth')
                assert 'undefined' not in page.inner_text('main')
    assert not errors,errors
    browser.close()
