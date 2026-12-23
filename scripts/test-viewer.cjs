const assert=require("node:assert/strict");
const {spawn,execFileSync}=require("node:child_process");
const {once}=require("node:events");
const {chromium}=require("playwright");
const site=require("../evidence-private/site.json");
const env={...process.env,CORTEX_API_USERNAME:site.writer.username,CORTEX_API_KEY:site.writer.key,
 CORTEX_CATEGORY_ID:String(site.film),CORTEX_EDITOR_IDS:site.writer.id+","+site.editor.id,
 CORTEX_BASE_URL:"http://127.0.0.1:4591/"};
assert.equal(process.env.CORTEX_DISPOSABLE_ORIGIN,"http://127.0.0.1:4591");
assert(site.film);
const server=spawn("target/debug/cortex-viewer",[],{env});
const fixture=action=>execFileSync("bash",["scripts/fixture.sh",action],{stdio:"inherit"});
(async()=>{
 const url=(await Promise.race([once(server.stdout,"data"),once(server,"exit").then(()=>{throw Error("Viewer stopped")})]))[0].toString().trim();
 const origin=new URL(url).origin;
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
 const page=await browser.newPage({reducedMotion:"reduce"});
 page.setDefaultTimeout(45000);
 page.on("pageerror",e=>console.error(e.message));
 page.on("response",r=>{if(r.status()>=400) console.error(r.status(),new URL(r.url()).pathname)});
 page.on("console",msg=>{if(msg.type()==="error")console.error(msg.text().slice(0,140))});
 const token=url.split("#")[1];
 const request=(host,from,auth)=>page.request.post(origin+"/graph",{headers:{Host:host,Origin:from,"X-Cortex":auth}});
 const host=new URL(url).host;
 for(const attempt of [[host,origin,"invalid"],[host,"http://example.org",token],["example.org",origin,token]]){
  assert.equal((await request(...attempt)).status(),403)
 }
 const bodies=[];
 page.on("response",r=>bodies.push(r.body().catch(()=>Buffer.alloc(0))));
 await page.goto(url);
 await page.waitForFunction(()=>document.querySelector("[role=status]")?.textContent.includes("…")===false);
 console.log(await page.locator("[role=status]").textContent());
 await page.getByText("32 topics / 53 links").waitFor();
 assert.equal(page.url(),origin+"/");
 const zephyr=page.getByRole("button",{name:"Zephyr"});
 await zephyr.focus();await zephyr.press("Enter");
 await page.getByRole("heading",{name:"Zephyr"}).waitFor();
 await page.fill("#q","Where does Zephyr run?");
 await page.click("form button");
 const link=page.locator("article").filter({hasText:"Oslo"}).locator("a");
 await link.waitFor();
 assert.equal(await link.getAttribute("href"),env.CORTEX_BASE_URL+"t/-/"+site.film_topics[2]+"/3");
 assert.equal(await page.locator("article").count(),4);
 await page.screenshot({path:"evidence-private/viewer.png"});
 try{
  fixture("revoke");
  await page.getByRole("button",{name:"Refresh"}).click();
  await page.getByText("No matching memories").waitFor();
  assert.equal(await page.locator("article,details button").count(),0)
 }finally{fixture("restore")}
 for(const body of await Promise.all(bodies))assert(!body.includes(site.writer.key));
 console.log("Viewer passed origin, token, keyboard, citation and revocation checks")
 }finally{await browser.close()}
})().catch(e=>{console.error(e.message);process.exitCode=1}).finally(()=>server.kill());
