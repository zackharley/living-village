"""Offline UI smoke test. Requires Python Playwright and Chromium."""
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as p:
    browser = p.chromium.launch(executable_path="/usr/bin/chromium", args=["--no-sandbox"])
    page = browser.new_page()
    page.set_default_timeout(3500)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.set_content(Path("Observatory.html").read_text(), timeout=60000)
    for width in [1280, 375]:
        page.set_viewport_size({"width": width, "height": 850})
        for i in range(29):
            page.locator("nav button").nth(i).click()
            if i == 28:
                assert "16 of 49" in page.inner_text("#daily112")
                page.select_option("#run112","2")
                assert "49 of 49" in page.inner_text("#daily112")
            if i == 27:
                assert "John 44" in page.inner_text("#work111") and "Rose 22" in page.inner_text("#work111")
                page.select_option("#v111","53")
                assert "203" in page.inner_text("#pre111")
                page.select_option("#p111","23")
                page.select_option("#c111","town")
                assert "Peter 23" in page.inner_text("#work111")
                page.select_option("#v111","7")
                page.select_option("#origin111","99")
                assert page.locator("#work111 tr").count()>=10
            if i == 26:
                assert "Peter 23 · Died on day 8" in page.inner_text("#out107")
                page.select_option("#person107","38")
                page.select_option("#bid107","shock")
                assert "market labour" in page.inner_text("#out107")
                page.select_option("#rules107","0")
                page.select_option("#v107","7")
                assert "All 49 survived" in page.inner_text("#out107")
            if i == 25:
                assert "52" in page.inner_text("#o106")
                page.select_option("#c106","premium")
                assert "Matilda 8" in page.inner_text("#o106")
                page.select_option("#v106","7")
                assert "Alan 41" not in page.inner_text("#o106")
            if i == 24:
                assert "Alan 9" in page.inner_text("#t105")
                page.click('#j105 button[data-day="4"]')
                assert "Conversion in progress" in page.inner_text("#t105")
                page.click('#j105 button[data-day="60"]')
                assert "Hugh 41" in page.inner_text("#t105")
                page.select_option("#v105","53")
                assert "Alan 41" in page.inner_text("#t105")
                page.select_option("#c105","premium")
                assert "Joinery" in page.inner_text("#t105")
            if i == 23:
                assert "13671" in page.inner_text("#out90")
                page.select_option("#v90","7")
                page.select_option("#c90","premium")
                assert "5604" in page.inner_text("#books90")
                page.select_option("#d90","30")
                assert "4830" in page.inner_text("#books90")
            if i == 22:
                assert "84183" in page.inner_text("#result86")
                page.select_option("#seed86","7")
                assert "7841" in page.inner_text("#result86")
                page.select_option("#case86","0")
                assert page.locator("#result86 table").first.locator("tr").count()==3
            if i == 21:
                assert "14 loaves" in page.inner_text("#turns79")
                page.select_option("#person79","hugh")
                assert "Agnes 37" in page.inner_text("#turns79")
                assert "5 wood" in page.inner_text("#turns79")
                deaths=page.locator("#result79 tr").nth(6).locator("td").nth(1)
                assert deaths.inner_text()=="37"
                page.select_option("#seed79","7")
                assert deaths.inner_text()=="2"
                page.select_option("#supply79","0")
                assert deaths.inner_text()=="49"
            if i == 20:
                page.select_option("#town71","2")
                page.select_option("#case71","hold")
                row = page.locator("#out71 tr").nth(10)
                assert row.locator("td").all_text_contents() == ["50","49","5","0","32","32","0"]
                page.select_option("#case71","hold_reserve")
                assert page.locator("#out71 tr").last.locator("td").nth(1).inner_text() == "49"
            if i == 19:
                assert "John 10" in page.inner_text("#jobs708")
                page.select_option("#path708","combined")
                assert "Agnes 41" in page.inner_text("#jobs708")
                page.select_option("#v708","53")
                assert "Matilda gets five coins" in page.inner_text("#food708")
            if i == 18:
                assert "miller" in page.inner_text("#out70")
                page.select_option("#day70","7")
                assert "forester" in page.inner_text("#out70")
                page.select_option("#town70","9")
                assert "Only smith dies" in page.inner_text("#out70")
                assert "Matilda" not in page.inner_text("#out70")
            if i == 17:
                assert "1927" in page.inner_text("#out63")
                page.select_option("#arm63","open")
                assert "94 coins" in page.inner_text("#goods63")
                page.select_option("#v63","7")
                assert "940" in page.inner_text("#out63")
                page.select_option("#d63","1")
                assert "940" not in page.inner_text("#out63")
            if i == 16:
                assert "Agnes 30" in page.inner_text("#out62")
                page.select_option("#v62","0")
                assert "Thomas" in page.inner_text("#out62")
                page.select_option("#trial62","69")
                assert "14" in page.inner_text("#year62")
            if i == 15:
                assert "declined collection" in page.inner_text("#out61")
                page.select_option("#seed61","25")
                assert "began lay burial" in page.inner_text("#out61")
                page.select_option("#blood61","unmarked")
                assert "9 h 45 min" in page.inner_text("#out61")
                assert "45 h 33 min" in page.inner_text("#compare60")
                page.select_option("#trial60","7")
                assert "M60" in page.inner_text("#compare60")
                assert "84 h 4 min" in page.inner_text("#life50")
                page.select_option("#seed50","44")
                page.select_option("#home50","0")
                assert "Village 44 · Cottage 1" in page.inner_text("#life50")
            if i == 14:
                assert "2,935" in page.inner_text("#courtRows")
                page.select_option("#courtSeed","7")
                assert "31" in page.inner_text("#courtRows")
            if i == 13:
                assert "Village 7" in page.inner_text("#shortView")
                page.select_option("#shortSeed","5")
                assert "Village 5" in page.inner_text("#shortView")
            if i == 12:
                assert "village 7" in page.inner_text("#foodDay")
                assert "1,811" in page.inner_text("main")
                page.select_option("#foodSeed", "99")
                assert "village 99" in page.inner_text("#foodDay")
            if i == 11:
                assert "21:33" in page.inner_text("#morning")
                page.click("#case7")
                assert "10:04" in page.inner_text("#morning")
                page.select_option("#crisisSeed", "637")
                assert "farmer" in page.inner_text("#morning")
                page.select_option("#crisisSeed", "999")
                assert "Village 999" in page.inner_text("#morning")
            if i == 10:
                assert "What happened to Agnes?" in page.inner_text("main")
                if page.locator("#outlier option").count():
                    assert "Actor" in page.inner_text("#trail")
            if i == 9:
                assert "Agnes 33" in page.inner_text("#case27")
                page.select_option("#pattern", "1")
                assert "William" in page.inner_text("#case27")
                page.select_option("#pattern", "3")
                assert "Peter 21" in page.inner_text("#case27")
                assert "Alan 11" in page.inner_text("main")
            if i == 8:
                assert "Hugh 13" in page.inner_text("main")
                assert page.inner_text("main").count("10:18:30") == 4
            if i == 7:
                assert "William received nothing" in page.inner_text("main")
                assert page.locator("main tr").count() == 9
            if i == 6:
                assert "Hugh 46" in page.inner_text("main")
                assert "Edith 39" in page.inner_text("main")
                continue
            if i == 0:
                assert "Margaret had" in page.inner_text("main") or "She had 489 coins" in page.inner_text("main")
                page.get_by_text("Compare both mornings").click()
                assert "We waited" in page.inner_text("main")
                page.locator(".tale").first.click()
                assert "13:37" in page.inner_text("main")
                page.locator("summary").last.click()
                assert "Peter 22" in page.inner_text("main")
                page.get_by_text("Follow Peter").click()
                assert page.input_value("#who") == "22"
                page.locator("nav button").first.click()
                page.locator(".tale").nth(1).click()
                assert "10:26" in page.inner_text("main")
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
                frame = page.frame_locator("iframe")
                assert "11:01" in frame.locator("#intro").inner_text()
                frame.get_by_role("button", name="The killer leaves").click()
                assert "10:25" in frame.locator("#intro").inner_text()
                page.frame_locator("iframe").locator("#person").select_option("2")
            if i == 5:
                assert page.locator("#resident option").count() == 46
                assert "Peter had 220 coins" in page.inner_text("#finding")
                assert "43 of those" in page.inner_text("#reach")
                page.click("#edith")
                assert "together reversed both" in page.inner_text("#finding")
                page.click("#peter")
                page.click("#another")
                page.select_option("#resident", "1")
                assert "Unexplained" in page.locator("#finding").text_content()
                page.select_option("#village", "7")
                page.select_option("#resident", "22")
                assert "month" in page.inner_text("#finding")
                page.select_option("#village", "6")
                page.click("#loglink")
                assert page.input_value("#day") == "181"
                page.locator("nav button").nth(5).click()
            if i == 4:
                assert page.locator("a[download]").count() > 10
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), (width,i)
    assert not errors, errors
    browser.close()
