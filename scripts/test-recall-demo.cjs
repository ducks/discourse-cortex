const assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url");
const {chromium}=require("playwright");
const report=require("../evidence-private/meta-expanded-report.json");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 try{
  const page=await browser.newPage({viewport:{width:1440,height:940}});
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("request",r=>{if(!/^(file|data):/.test(r.url()))errors.push(r.url())});
  await page.goto(pathToFileURL("evidence-private/recall-demo.html").href);
  await page.evaluate(()=>document.fonts.ready);
  const cards=page.locator("article");
  assert.equal(await cards.last().locator(".match").getAttribute("href"),"https://meta.discourse.org/t/-/167583/1");
  await page.screenshot({path:"evidence-private/recall-demo.png",fullPage:true});
  for(const mode of ["lexical","graph","hybrid","explore","selective"]){
   await cards.last().locator("select").selectOption(mode);
   const rows=await page.evaluate(()=>{
    const picker=document.querySelector('#case');
    return Array.from(picker.options,option=>{
     picker.value=option.value;
     picker.dispatchEvent(new Event("change"));
     return Array.from(document.querySelectorAll('article:last-child .row'),a=>a.href);
    })
   });
   assert.deepEqual(rows,report.cases.map(c=>c.hits[mode].map(([t,p])=>"https://meta.discourse.org/t/-/"+t+"/"+p)));
  }
  await page.setViewportSize({width:390,height:844});
  for(const name of ["Shared edits","Translation","Graph wins","No answer"]){
   await page.getByRole("button",{name,exact:true}).click();
   assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  }
  assert.equal(await cards.last().locator(".row").count(),0);
  await page.screenshot({path:"evidence-private/recall-phone.png",fullPage:true});
  assert.deepEqual(errors,[]);
  console.log("Verified all five rankings, original citations, offline use and mobile layout");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
