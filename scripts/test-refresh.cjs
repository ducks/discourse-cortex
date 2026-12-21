const assert=require("node:assert/strict");
const {spawn,execFileSync}=require("node:child_process");
const {once}=require("node:events");
const {chromium}=require("playwright");
const probe=process.argv[2]==="--probe";
const {readPlan,runPlan}=require("./viewer-plan.cjs");
const plan=process.argv[2]==="--plan"?readPlan(process.argv[3]):null;
const base="http://127.0.0.1:4591";
assert.equal(process.env.CORTEX_DISPOSABLE_ORIGIN,base);
const fixture=action=>execFileSync("bash",["scripts/fixture.sh",action],{stdio:"inherit"});
fixture("discovery");
const site=require("../evidence-private/site.json");
const env={CORTEX_API_USERNAME:site.writer.username,CORTEX_API_KEY:site.writer.key,
 CORTEX_CATEGORY_ID:String(site.native),CORTEX_BASE_URL:base+"/",CORTEX_DISCOVER:"1",CORTEX_EVENTS:"1",CORTEX_TRACE:"1"};
const server=spawn(require("node:path").resolve("target/debug/cortex-viewer"),[],{env,cwd:probe?process.argv[3]:plan?process.argv[4]:process.cwd()});
let trace="";
server.stderr.on("data",buf=>trace+=buf);
const fresh=(...args)=>JSON.parse(execFileSync("target/debug/cortex",args,{env,stdio:["ignore","pipe","pipe"]}));
(async()=>{
 const url=(await Promise.race([once(server.stdout,"data"),once(server,"exit").then(()=>{throw Error("Viewer stopped")})]))[0].toString().trim();
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
 const page=await browser.newPage({reducedMotion:"reduce"});
 page.setDefaultTimeout(45000);
 const changes=[];
 page.on("response",async r=>{
  if(r.url().endsWith("/changes") && r.ok())changes.push(await r.json());
 });
 const compare=async()=>{
   const hits=fresh("recall","Zephyr","--mode","graph","--explain","--limit","10").hits;
   const graph=fresh("graph");
   assert.deepEqual(await page.locator("article p").allTextContents(),hits.map(h=>h.excerpt));
   assert.deepEqual(await page.locator("details button").allTextContents(),graph.nodes.map(t=>t.title));
 };
 await page.goto(url);
 await page.getByText("3 topics / 2 links").waitFor();
 await page.fill("#q","Zephyr");
 const submitted=page.waitForRequest(r=>r.method()==="POST" && r.url().endsWith("/search"));
 await page.click("form button");
 assert.equal((await submitted).postData(),"Zephyr");
 await page.locator("article").filter({hasText:"Helsinki"}).waitFor();
 await page.getByText("Live",{exact:true}).waitFor();
 assert(trace.includes("POST /api/event-polls"));
 assert(changes.length>=1 && !changes.at(-1).changed);
 console.log("Idle event subscription verified");
 if(plan){
   const capture=process.env.CORTEX_CAPTURE;
   if(capture)await page.setViewportSize({width:1220,height:1050});
   await runPlan(page,plan,compare,capture?require("./review-capture.cjs")(page,capture):null);
   return;
 }
 fixture("native-edit");
 await page.locator("article").filter({hasText:"Oslo"}).waitFor();
 assert(changes.some(c=>c.changed&&!c.fallback));
 await compare();
 console.log("Edit arrived through a Discourse event");
 // Block the next poll until the edit commits, then discard its real response.
 const before=changes.length;
 let dropped=false;
 const recovery=page.waitForRequest(r=>dropped && r.method()==="POST" && /\/(graph|search)$/.test(r.url()),{timeout:180000});
 const failed=page.waitForEvent("requestfailed",{predicate:r=>r.url().endsWith("/changes"),timeout:180000});
 await page.route("**/changes",async route=>{
   fixture("native-move");
   const response=await route.fetch();
   assert(response.ok());
   const state=await response.json();
   assert(state.changed&&!state.fallback);
   dropped=true;
   await route.abort("connectionreset");
 },{times:1});
 const [,request]=await Promise.all([failed,recovery]);
 if(probe && request.url().endsWith("/graph")){
   console.log("CORTEX_PROBE dropped-change graph-only");
   process.exitCode=42;
   return;
 }
 assert(request.url().endsWith("/search"));
 assert.equal(request.postData(),"Zephyr");
 await page.locator("article").filter({hasText:"Bergen"}).waitFor();
 assert.equal(await page.inputValue("#q"),"Zephyr");
 assert.equal(changes.length,before);
 await compare();
 console.log("Dropped edit response recovered with active search and graph intact");
 if(probe){
   await page.getByText("Live",{exact:true}).waitFor();
   assert(changes.length>before && !changes.at(-1).changed && !changes.at(-1).fallback);
   console.log("CORTEX_PROBE dropped-change search-and-watch");
   return;
 }
 await page.context().setOffline(true);
 await page.getByText("Reconnecting",{exact:true}).waitFor();
 assert.equal(await page.locator("article,details button").count(),0);
 fixture("native-delete");
 await page.context().setOffline(false);
 await page.getByText("2 topics / 1 links").waitFor();
 await compare();
 console.log("Offline deletion reconciled on reconnect");
 try{
  fixture("revoke");
  await page.getByText("No matching memories").waitFor();
  await compare();
  console.log("Revocation cleared the graph and results");
 }finally{fixture("restore")}
 await page.evaluate(()=>window.dispatchEvent(new Event("focus")));
 await page.getByText("2 topics / 1 links").waitFor();
 await compare();
 assert(!trace.includes(site.writer.key));
 assert(!trace.split("\n").some(line=>line.startsWith("POST")&&line!=="POST /api/event-polls"));
 console.log("Focus restored visible results without writes");
 }finally{await browser.close()}
})().catch(e=>{console.error(e.message,trace.split("\n").slice(-10));process.exitCode=1}).finally(()=>server.kill());
