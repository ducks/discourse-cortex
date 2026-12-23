const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");

module.exports=(page,side)=>{
 assert(["before","after"].includes(side));
 const folder=path.join(__dirname,"../evidence-private/review-capture");
 fs.mkdirSync(folder,{recursive:true});
 const states={};
 return async (step,request)=>{
   await page.evaluate(()=>document.fonts.ready);
   const input=await page.inputValue("#q");
   const hits=await page.locator("article p").allTextContents();
   const endpoint=request?new URL(request.url()).pathname:step==="search"?"/search":null;
   const query=request?request.postData():step==="search"?"Zephyr":null;
   assert.equal(input,step==="search"?"Zephyr":"Unsubmitted");
   assert(!query||query==="Zephyr");
   assert.equal(hits.length,step==="refresh" && side==="before"?0:3);
   const image=await page.screenshot({type:"png",fullPage:true,animations:"disabled"});
   states[step]={input,hits,endpoint,query,image:image.toString("base64")};
   if(step==="refresh")fs.writeFileSync(path.join(folder,side+".json"),JSON.stringify(states));
 };
};
