const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const site = require("../evidence-private/site.json");
const [url, role] = process.argv.slice(2);
const base = "http://127.0.0.1:4591";
assert.equal(new URL(url).origin, base);
const user = site[role];
const city = role === "editor" ? "Oslo" : "Paris";
(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  const page = await browser.newPage();
  page.setDefaultTimeout(35000);
  page.on("response",r=>{if (r.status()>=400 || r.request().isNavigationRequest()) console.error(r.status(),new URL(r.url()).pathname)});
  try {
    await page.goto(base + "/login");
    await page.fill("#login input[name=login]", user.username);
    await page.fill("#login input[type=password]", user.password);
    await page.click("#login button");
    await page.waitForURL(base+"/");
    await page.goto(url);
    await page.waitForSelector('#logout[data-id="'+user.id+'"]');
    await page.getByText(/Parcel runs in Dublin/).first().waitFor();
    const statement = "Parcel runs in " + city + ".";
    const existing = page.locator("#results article").filter({hasText: statement});
    if (!(await existing.count())) {
      await page.fill("#reply textarea", "Cortex v1 correct base=1\n\n" + statement);
      await page.click("#reply button");
    }
    await existing.first().waitFor();
    assert.equal(await existing.count(), 1);
    assert.equal(await existing.locator("strong").textContent(), user.username);
    await page.screenshot({path:"evidence-private/"+role+".png",fullPage:true});
    console.log(JSON.stringify({role,city,published:true}));
  } catch(error) {
    console.error(await page.locator("[role=alert]").first().textContent({timeout:500}).catch(()=>"No forum alert"));
    throw error;
  } finally { await browser.close(); }
})().catch(e=>{console.error(e.message);process.exitCode=1});
