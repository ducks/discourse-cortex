const {chromium}=require("playwright"), assert=require("node:assert/strict"),fs=require("fs");
const site=require("../evidence-private/site.json"),hit=require("./tmp/before.json").hits[2];
const base="http://127.0.0.1:4591",user=site.editor;
assert.equal(process.env.CORTEX_DISPOSABLE_ORIGIN,base);
assert.equal(new URL(hit.url).origin,base);
assert.equal(hit.topicId,site.film_topics[2]);
const font=fs.readFileSync("web/node_modules/@fontsource-variable/manrope/files/manrope-latin-wght-normal.woff2").toString("base64");
(async()=>{
const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
try{
const page=await browser.newPage({viewport:{width:1440,height:990},deviceScaleFactor:1.5});
await page.goto(base+"/login");
await page.fill("#login input[name=login]",user.username);
await page.fill("#login input[type=password]",user.password);
await page.click("#login button");
await page.waitForURL(base+"/");
await page.goto(hit.url);
await page.waitForSelector('#logout[data-id="'+user.id+'"]');
await page.getByText(/Did the migration finish/).first().waitFor();
await page.addStyleTag({content:`
@font-face{font-family:M;src:url(data:font/woff2;base64,${font});font-weight:200 900}
*{box-sizing:border-box}body{width:1440px!important;max-width:none!important;padding:0 108px!important;margin:0!important;background:#fcfaf6!important;color:#132032!important;font:600 32px/1.34 M!important;display:block!important}
body>*:not(header,main,#logout,#reply){display:none!important}
header{border-bottom:2px solid #e3e0d9;padding:30px 0;display:flex;align-items:center;gap:18px}
header a{font:850 39px M;color:#132032;text-decoration:none;letter-spacing:-1.5px}
header:before{content:"";width:42px;height:42px;border-radius:50% 50% 50% 4px;background:radial-gradient(circle at 52% 48%,#fcfaf6 38%,transparent 40%),conic-gradient(#10a7ab,#09b8c8,#ffc342,#ef6b55,#10a7ab)}
header:after{content:"/     Infrastructure";color:#526379;font-weight:500;font-size:28px;white-space:pre}
#logout{position:absolute;top:33px;right:110px;font-size:25px;color:#46677a}#logout>*{display:none}
h1{font:800 64px/1.2 M!important;letter-spacing:-2px;margin:40px 0 23px!important}
#results{display:block!important}
article{border:none!important;border-top:2px solid #e3e0d9!important;position:relative;padding:28px 0 32px 102px!important;margin:0!important;background:none!important}
article strong{font:800 28px M;color:#116a6b}
article:before{content:"W";background:#175660;color:white;position:absolute;left:0;top:32px;width:74px;height:74px;border-radius:50%;display:grid;place-items:center;font:800 29px M}
article:nth-child(2):before{content:"V";background:#7466a0}
article:nth-child(3):before{content:"E";background:#006e52}
article p{white-space:pre-line;margin:9px 0 0!important;line-height:1.45}
article small{display:block;font:600 23px M;color:#677580;margin-top:12px}
#reply{position:relative;margin-top:16px}
#reply textarea{font:600 32px/1.28 M;padding:24px;width:100% !important;height:202px;border:3px solid #168d84;border-radius:15px;resize:none;outline:none;caret-color:transparent;background:white;color:#132032}
#reply button{position:absolute;right:23px;bottom:25px;font:800 27px M;padding:12px 28px;background:#116d65;color:white;border:none;border-radius:9px}
`});
async function format(){
await page.evaluate(async()=>{
await document.fonts.ready;
for(const p of document.querySelectorAll('article p')){
 if(p.querySelector('small'))continue;
 const txt=p.textContent;
 if(txt.includes("Cortex v1 remember")){
    const i=txt.indexOf("Source:");
    const meta=document.createElement("small");meta.textContent=txt.slice(i,txt.indexOf("Cortex v1")).trim();
    p.textContent=txt.slice(0,i).trim();p.append(meta)
 }else if(txt.includes("Cortex v1 correct")){
    const meta=document.createElement("small");meta.textContent="Correction to post #1";
    p.textContent=txt.slice(txt.indexOf("Our primary")).trim();p.append(meta)
 }
}
});
}
const snap=async name=>{await format();await page.screenshot({path:'film/tmp/'+name+'.png'})};
if(!await page.getByText(/runs in Oslo/).count()){
 await snap('open');
 await page.click('#reply textarea');
 const text="Cortex v1 correct base=1\n\nOur primary cluster runs in Oslo.";
 for(const [n,name] of [[0,"blank"],[text.length,"compose"]]){
   await page.fill('#reply textarea',text.slice(0,n));await snap(name);
 }
 if(process.argv.includes("--submit")){
 await page.click('#reply button');
 await page.locator("article").filter({hasText:"runs in Oslo"}).first().waitFor();
 }
}
if(await page.locator("article").filter({hasText:"runs in Oslo"}).count()){
 await snap('posted');console.log('Editor reply confirmed in the forum')
}
}finally{await browser.close()}
})().catch(e=>{console.error(e.message);process.exitCode=1})
