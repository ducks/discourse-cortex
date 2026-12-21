const {chromium}=require("playwright");
const assert=require("node:assert/strict");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
  const page=await browser.newPage({viewport:{width:1440,height:980}});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  await page.goto("http://127.0.0.1:4597/");
  await page.locator(".transport").waitFor({timeout:180000});
  const first=await page.textContent(".transport");
  console.log(first);
  assert.match(first,/Live/);
  await page.waitForFunction(previous=>document.querySelector(".transport").textContent!==previous,first,{timeout:150000});
  await page.locator(".switch button").last().click();
  assert.equal(await page.locator(".stage g").count(),12);
  await page.screenshot({path:"evidence-private/society-live.png",fullPage:true});
  await page.locator(".results").waitFor({timeout:600000});
  assert.match(await page.textContent(".transport"),/24 \/ 24/);
  assert.deepEqual(errors,[]);
  console.log("Verified live progression, Cortex graph and completed results");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
