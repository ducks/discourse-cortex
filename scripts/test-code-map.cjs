const assert = require("node:assert/strict");
const {pathToFileURL} = require("node:url");
const {chromium} = require("playwright");

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage({viewport:{width:1360,height:950}});
    page.setDefaultTimeout(4000);
    await page.goto(pathToFileURL("evidence-private/code.html").href+"#spec%3A023-investigate");
    const view = page.locator("#view");
    await view.locator(":scope > code").filter({hasText:"tests/investigate.rs"}).waitFor();
    assert((await view.innerText()).includes("A reader cannot search"));
    await page.screenshot({path:"evidence-private/code.png"});
    await view.locator("button").filter({hasText:"022-meta-sample"}).click();
    await view.getByRole("heading",{name:/Expand anonymous/}).waitFor();
    await page.fill("#filter","src/investigate.rs");
    await page.locator("#list button").filter({hasText:"023-investigate"}).click();
    await view.getByText("make investigate",{exact:true}).waitFor();
    console.log("Verified rationale, test, dependency navigation and path search");
  } finally {
    await browser.close();
  }
})().catch(e=>{console.error(e);process.exitCode=1});
