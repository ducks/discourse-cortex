const {chromium}=require("playwright");
const assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
  const page=await browser.newPage({viewport:{width:1440,height:960},offline:true});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
  await page.goto(pathToFileURL("evidence-private/review-demo.html").href);
  await page.evaluate(()=>document.fonts.ready);
  const read=()=>page.locator(".metrics strong").allTextContents();
  assert.deepEqual(await read(),["0 results","3 results"]);
  await page.screenshot({path:"evidence-private/review-demo.png",fullPage:true});
  await page.click("#play");
  assert.deepEqual(await read(),["3 results","3 results"]);
  await page.getByText("No request sent").first().waitFor();
  await page.getByText("0 results").waitFor();
  await page.click("#after .shot");
  await page.locator("dialog img").waitFor();
  await page.keyboard.press("Escape");
  await page.click("#proof");
  assert((await page.textContent("#plan")).includes("draft"));
  await page.click("#close");
  await page.setViewportSize({width:390,height:844});
  for(const n of [0,1,2]){
   await page.locator(".step").nth(n).click();
   await page.evaluate(()=>Promise.all([...document.images].map(i=>i.decode())));
   assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth));
  }
  await page.screenshot({path:"evidence-private/review-mobile.png",fullPage:true});
  assert.deepEqual(errors,[]);
  console.log("Verified offline replay, evidence, enlargement and mobile steps");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
