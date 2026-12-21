const {chromium}=require("playwright");
const {pathToFileURL}=require("node:url");
const assert=require("node:assert/strict");

(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
  const page=await browser.newPage({viewport:{width:1440,height:980},offline:true});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
  page.setDefaultTimeout(7000);
  await page.goto(pathToFileURL("evidence-private/society.html").href);
  await page.locator(".stage g").first().waitFor();
  await page.evaluate(()=>document.fonts.ready);
  await page.screenshot({path:"evidence-private/society.png",fullPage:true});
  assert.equal(await page.locator(".stage g").count(),12);
  assert.equal(await page.locator(".stage line").count(),12);
  await page.locator(".batches button").last().click();
  assert.match(await page.textContent(".results h2"),/1000/);
  assert.equal(await page.locator("tbody tr").count(),4);
  await page.locator(".batches button").first().click();
  const pair=await page.textContent(".inspector h2");
  const draw=await page.textContent(".inspector .line span");
  for(let i=0;i<4;i++){
   await page.locator(".switch button").nth(i).click();
   assert.equal(await page.textContent(".inspector h2"),pair);
   assert.equal(await page.textContent(".inspector .line span"),draw);
   assert.equal(await page.textContent(".choices .chosen b"),(await page.locator(".pair button").first().innerText()).split("\n")[0].split(" · ")[1]);
  }
  await page.locator(".stage g").first().click();
  assert.match(await page.textContent(".inspector h2"),/^Ash meets/);
  await page.locator(".bars button").first().click();
  assert.equal(await page.inputValue("input"),"0");
  await page.locator(".play").click();
  await page.waitForFunction(()=>document.querySelector("input").value!=="0");
  await page.locator(".play").click();
  await page.locator(".guide").click();
  await page.locator("dialog").waitFor();
  await page.keyboard.press("Escape");
  await page.setViewportSize({width:390,height:844});
  await page.screenshot({path:"evidence-private/society-mobile.png",fullPage:true});
  assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth));
  assert.deepEqual(errors,[]);
  console.log("Verified four modes, paired draws, selection, playback, rules and offline mobile layout");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
