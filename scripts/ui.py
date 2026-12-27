from playwright.sync_api import sync_playwright
with sync_playwright() as p:
    b=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
    t=b.new_page()
    errors=[]
    t.on('pageerror',lambda e: errors.append(str(e)))
    t.goto('http://127.0.0.1:7878')
    t.wait_for_selector('svg g',timeout=3000)
    def click(text):
        with t.expect_response(lambda r:r.request.method=='POST'):
            t.get_by_role('button',name=text,exact=True).click()
        t.wait_for_function('!busy')
    click('Restore')
    click('Apply')
    t.select_option('#person','2')
    click('+1 min')
    assert 'Work unavailable' in t.inner_text('#profile')
    assert 'flee' in t.inner_text('#profile')
    assert 'blood' in t.inner_text('#here')
    click('+1 day')
    assert '49 living' in t.inner_text('#stats')
    click('Save branch')
    click('Step')
    click('Replay 1 day')
    a=t.inner_text('#stats').split('State ')[1]
    click('Replay 1 day')
    assert a==t.inner_text('#stats').split('State ')[1]
    t.select_option('#slots','0')
    click('Restore')
    assert '50 living' in t.inner_text('#stats')
    assert not errors,errors
    print('Inspector smoke passed')
    b.close()
