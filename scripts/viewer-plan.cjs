const assert=require("node:assert/strict");
const fs=require("node:fs");

function readPlan(file){
 const {actions,checks}=JSON.parse(fs.readFileSync(file,"utf8"));
 assert(Array.isArray(actions) && actions.length>=2 && actions.length<=5 && actions[0]==="search");
 const edit=["draft","clear"].includes(actions[1])?actions[1]:null;
 const triggers=actions.slice(edit?2:1);
 assert(triggers.length && triggers.every(t=>["focus","online","refresh"].includes(t)));
 assert(Array.isArray(checks) && checks.length<=3 && new Set(checks).size===checks.length);
 assert(checks.every(c=>["input","results","request"].includes(c)));
 assert(checks.includes("request") || checks.includes("results"));
 return {edit,triggers,checks};
}

async function runPlan(page,plan,compare,capture){
 const {edit,triggers,checks}=plan;
 const input=edit==="draft"?"Unsubmitted":edit==="clear"?"":"Zephyr";
 if(capture)await capture("search");
 if(edit)await page.fill("#q",input);
 if(capture && edit)await capture(edit);
 let request;
 for(const trigger of triggers){
   const response=page.waitForResponse(r=>r.request().method()==="POST" && /\/(graph|search)$/.test(r.url()));
   if(trigger==="refresh")await page.getByRole("button",{name:"Refresh",exact:true}).click();
   else await page.evaluate(name=>window.dispatchEvent(new Event(name)),trigger);
   const read=await response;
   assert(read.ok());
   request=read.request();
   await read.finished();
   await page.getByText("Live",{exact:true}).waitFor();
 }
 if(capture)await capture("refresh",request);
 const search=request.url().endsWith("/search") && request.postData()==="Zephyr";
 const count=await page.locator("article").count();
 console.log("Viewer read",new URL(request.url()).pathname,"with",count,"results");
 if(checks.includes("input") || edit)assert.equal(await page.inputValue("#q"),input);
 if(!search && request.url().endsWith("/graph") && count===0){
   console.log("CORTEX_PLAN graph-only");
   process.exitCode=42;
   return;
 }
 if(checks.includes("request"))assert(search);
 if(checks.includes("results"))await compare();
 console.log("CORTEX_PLAN passed");
}
module.exports={readPlan,runPlan};
