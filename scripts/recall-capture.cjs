const {chromium}=require("playwright");
const {pathToFileURL}=require("node:url");
const {execFileSync,spawnSync}=require("node:child_process");
const fs=require("node:fs/promises");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM});
 const dir=await fs.mkdtemp("evidence-private/recall-");
 const size={width:1440,height:810};
 let file;
 try{
  const page=await browser.newPage({viewport:size,recordVideo:{dir,size}});
  await page.goto(pathToFileURL("evidence-private/recall-demo.html").href);
  await page.evaluate(async()=>{
    // Keep the search and both result columns in view throughout the recording.
    document.querySelector(".intro").textContent="Same Discourse topics, different rankings. Green marks the discussion we expected to find.";
    const style=document.createElement("style");
    style.textContent=`
      main{padding-block:10px;max-width:1300px}
      header{padding-bottom:8px}
      section{padding:9px 0}
      h1{font-size:32px}
      .intro{display:block;margin:4px 0 9px;font-size:17px}
      #examples{margin-top:8px}
      #examples button{font-size:15px}
      #summary{font-size:21px}
      aside{margin-bottom:8px}
      .top{padding:10px 14px}
      .row{min-height:46px;padding:6px 16px;font-size:16px}
      #benchmark{margin-top:10px;padding:6px 0 0}
      #benchmark p{margin:2px 0 6px}
      .stats{padding:7px 14px}
      footer{padding-top:6px}
    `;
    document.head.append(style);
    await document.fonts.ready;
    const cursor=document.createElement("div");
    cursor.style.cssText="position:fixed;pointer-events:none;top:0;left:0;width:22px;height:22px;background:#ffb33b;border-radius:50%;border:3px solid #15372f;box-shadow:0 0 0 6px #ffb33b44;transform:translate(1250px,382px);transition:transform .42s ease-in-out";
    document.body.append(cursor);
    window.point=(x,y)=>cursor.style.transform="translate("+(x-11)+"px,"+(y-11)+"px)";
    document.addEventListener("click",()=>cursor.animate([{boxShadow:"0 0 0 20px #ffb33baa"},{boxShadow:"0 0 0 5px #ffb33b44"}],400));
  });
  const wait=ms=>page.waitForTimeout(ms);
  const point=async el=>{
    const box=await el.boundingBox();
    await page.evaluate(([x,y])=>window.point(x,y),[box.x+box.width*.88,box.y+box.height*.72]);
    await wait(500);
  };
  await wait(400);
  for(const name of ["Graph wins","Translation","No answer"]){
    const button=page.getByRole("button",{name,exact:true});
    await point(button);
    await button.click();
    await point(page.locator(name==="No answer"?".blank":".match").first());
    await wait(1700);
  }
  await point(page.locator("#totals .stats").last());
  await wait(1500);
  await page.close();
  file=await page.video().path();
 }finally{await browser.close()}
 exportClip(file);
})().catch(e=>{console.error(e);process.exitCode=1});

function exportClip(file){
 // Start at the first frame with the orange pointer, after browser startup and layout.
 const pixels=execFileSync("ffmpeg",["-loglevel","error","-i",file,
   "-vf","fps=25,crop=6:6:1258:390,scale=1:1","-pix_fmt","rgb24","-f","rawvideo","-"]);
 const first=pixels.findIndex((r,i)=>i%3===0 && r>230 && pixels[i+1]>140 && pixels[i+1]<205 && pixels[i+2]<100);
 if(first<0)throw Error("Opening pointer missing");
 const proc=spawnSync("ffmpeg",["-loglevel","error","-y","-i",file,"-vf","fps=25,trim=start_frame="+first/3+",setpts=PTS-STARTPTS","-c:v","libx264","-threads","4","-crf","17","-pix_fmt","yuv420p","-movflags","+faststart","evidence-private/recall-demo.mp4"],{stdio:"inherit"});
 if(proc.status!==0)throw proc.error||Error("Video export failed");
}
