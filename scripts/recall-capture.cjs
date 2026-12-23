const {chromium}=require("playwright");
const {pathToFileURL}=require("node:url");
const {spawnSync}=require("node:child_process");
const fs=require("node:fs/promises");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 const dir=await fs.mkdtemp("evidence-private/recall-");
 const size={width:1440,height:960};
 let file;
 try{
  const page=await browser.newPage({viewport:size,recordVideo:{dir,size}});
  await page.goto(pathToFileURL("evidence-private/recall-demo.html").href);
  await page.evaluate(async()=>{
    await document.fonts.ready;
    const cursor=document.createElement("div");
    cursor.style.cssText="position:fixed;pointer-events:none;top:0;left:0;width:22px;height:22px;background:#ffb33b;border-radius:50%;border:3px solid #15372f;box-shadow:0 0 0 6px #ffb33b44;transform:translate(1040px,442px);transition:transform .56s ease-in-out";
    document.body.append(cursor);
    window.point=(x,y)=>cursor.style.transform="translate("+(x-11)+"px,"+(y-11)+"px)";
    document.addEventListener("click",()=>cursor.animate([{boxShadow:"0 0 0 20px #ffb33baa"},{boxShadow:"0 0 0 5px #ffb33b44"}],400));
  });
  const wait=ms=>page.waitForTimeout(ms);
  const point=async el=>{
    const box=await el.boundingBox();
    await page.evaluate(([x,y])=>window.point(x,y),[box.x+box.width*.8,box.y+box.height/2]);
    await wait(700);
  };
  await wait(4000);
  for(const name of ["Translation","Graph wins","No answer"]){
    const button=page.getByRole("button",{name,exact:true});
    await point(button);
    await button.click();
    await point(page.locator(name==="No answer"?".blank":".match").first());
    await wait(4200);
  }
  await point(page.locator("article").last().locator(".stats"));
  await wait(2200);
  await page.close();
  file=await page.video().path();
 }finally{await browser.close()}
 const proc=spawnSync("ffmpeg",["-loglevel","error","-y","-i",file,"-c:v","libx264","-threads","4","-crf","17","-pix_fmt","yuv420p","-movflags","+faststart","evidence-private/recall-demo.mp4"],{stdio:"inherit"});
 if(proc.status!==0)throw proc.error||Error("Video export failed");
})().catch(e=>{console.error(e);process.exitCode=1});
