const fs=require("node:fs"),{chromium}=require("playwright"),{spawn}=require("node:child_process"),{once}=require("node:events");
const {buildSync}=require("../web/node_modules/esbuild");
const b64=file=>fs.readFileSync(file).toString("base64");
const base="film/tmp/";
fs.mkdirSync(base,{recursive:true});
const input=process.argv.includes("--replay")?"film/replay/":base;
const audit=Object.fromEntries(["before","after"].map(k=>[k,JSON.parse(fs.readFileSync(input+k+".json"))]));
const captures=Object.fromEntries(["open","compose","posted"].map(k=>[k,"data:image/png;base64,"+b64(input+k+".png")]));
const css=Object.entries({Manrope:"-variable/manrope/files/manrope-latin-wght",News:"-variable/newsreader/files/newsreader-latin-wght",Plex:"/ibm-plex-mono/files/ibm-plex-mono-latin-500"}).map(([name,path])=>"@font-face{font-family:"+name+";font-weight:100 900;src:url(data:font/woff2;base64,"+b64("web/node_modules/@fontsource"+path+"-normal.woff2")+")}").join("");
const bundle=buildSync({entryPoints:["film/movie.js"],bundle:true,write:false}).outputFiles[0].text;
(async()=>{
const browser=await chromium.launch({executablePath:process.env.CHROMIUM,args:["--disable-gpu"]});
try{
 const page=await browser.newPage();
 await page.setContent('<style>'+css+'</style><canvas width="1920" height="1080"></canvas>');
 await page.evaluate(o=>Object.assign(window,o)&&true,{audit,captures});
 await page.addScriptTag({content:bundle});await page.evaluate(()=>window.ready.then(()=>true));
 async function frame(t,png=false){
  const raw=await page.evaluate(([t,png])=>{window.frame(t);return document.querySelector('canvas').toDataURL(png?'image/png':'image/jpeg',.965).split(',')[1]},[t,png]);
  return Buffer.from(raw,'base64')
 }
 if(process.argv.includes("--render")){
 const fps=30;
 const enc=spawn("ffmpeg",["-v","error","-y","-f","image2pipe","-vcodec","mjpeg","-framerate",String(fps),"-i","-","-vf","scale=in_range=full:out_range=tv:out_color_matrix=bt709,format=yuv420p","-c:v","libx264","-threads","6","-preset","fast","-crf","15","-colorspace","bt709","-color_trc","bt709","-color_primaries","bt709",base+"picture.mp4"],{stdio:["pipe","ignore","inherit"]});
 const done=once(enc,"exit");
 for(let f=0;f<43*fps;f++){
 if(f%90===0)console.log("second",f/fps);
 if(!enc.stdin.write(await frame(f/fps)))await once(enc.stdin,"drain");
 }
 enc.stdin.end();if((await done)[0])throw Error("Encoding failed");
 }else for(const t of [2,6,8,10,12.5,15,19,20,21.4,23,25.6,29.7,33,37,41])fs.writeFileSync(base+"frame"+t+".png",await frame(t,true));
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
