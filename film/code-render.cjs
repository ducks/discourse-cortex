const fs=require("node:fs"),assert=require("node:assert/strict");
const {execFileSync,spawn}=require("node:child_process"),{once}=require("node:events");
const {chromium}=require("playwright");
const capture=JSON.parse(fs.readFileSync("evidence-private/code-demo.json"));
const {request,result,inspection}=capture;
const source=result.matches[0], [peer,second]=source.related;
assert.equal(request.params.arguments.value,"discourse-cortex/src/events.rs:90");
assert.equal(source.key,"discourse-cortex/spec:016-refresh");
assert.equal(peer.project,"commons");
assert.equal(second.project,"llm-mux");
assert.equal(source.related.length,2);
assert.equal(Object.keys(result.projects).length,5);
assert(inspection.some(i=>i.commit===peer.implementation&&i.tests.includes("tests/delivery.py")));
function read(repo,sha,path){
 return execFileSync("git",["-C",repo,"show",sha+":"+path],{encoding:"utf8"}).split("\n");
}
const code=read(".",result.head,"src/events.rs")[89].trim();
const test=read("../commons",peer.implementation,"tests/delivery.py");
assert(code.includes("pub fn check"));
assert(test[123].includes("revoke before its access check"));
assert(test[143].includes('["items"] == []'));
assert(test[144].includes("access_lost"));
const input={value:request.params.arguments.value,code,sha:result.origin.commit.slice(0,10),
 why:source.metadata.why,peerWhy:peer.metadata.why,terms:peer.suggestion.terms,peerSha:peer.implementation.slice(0,10),
 lines:[test[143],test[144]],projects:Object.keys(result.projects)};
const fonts={Manrope:"-variable/manrope/files/manrope-latin-wght",News:"-variable/newsreader/files/newsreader-latin-wght",Plex:"/ibm-plex-mono/files/ibm-plex-mono-latin-500"};
const css=Object.entries(fonts).map(([name,path])=>"@font-face{font-family:"+name+";font-weight:100 900;src:url(data:font/woff2;base64,"+fs.readFileSync("web/node_modules/@fontsource"+path+"-normal.woff2").toString("base64")+")}").join("");
const output="film/tmp/code-";
fs.mkdirSync("film/tmp",{recursive:true});
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM,args:["--disable-gpu"]});
 try{
 const page=await browser.newPage();
 await page.setContent('<style>'+css+'</style><canvas width="1920" height="1080"></canvas>');
 await page.evaluate(data=>{window.data=data},input);
 await page.addScriptTag({path:"film/code-scenes.js"});
 await page.evaluate(async()=>{await Promise.all(["Manrope","News","Plex"].map(name=>document.fonts.load("500 32px "+name)));});
 async function frame(t){
  const jpg=await page.evaluate(t=>window.draw(t),t);
  return Buffer.from(jpg,"base64")
 }
 if(!process.argv.includes("--render")){
  for(const t of [3,8,13,19,25,30,34])fs.writeFileSync(output+t+".jpg",await frame(t));
  return;
 }
 const fps=24;
 const enc=spawn("ffmpeg",["-v","error","-y","-f","image2pipe","-vcodec","mjpeg","-framerate",String(fps),"-i","-","-f","f32le","-ar","48000","-ac","2","-i","film/tmp/score.f32","-t","35","-vf","scale=in_range=full:out_range=tv:out_color_matrix=bt709,format=yuv420p","-c:v","libx264","-threads","5","-preset","veryfast","-crf","16","-colorspace","bt709","-color_trc","bt709","-color_primaries","bt709","-af","atrim=end=35,afade=t=out:st=32:d=3,loudnorm=I=-16:LRA=9:TP=-1.5","-ar","48000","-c:a","aac","-b:a","192k","-movflags","+faststart",output+"history.mp4"],{stdio:["pipe","ignore","inherit"]});
 const done=once(enc,"exit");
 for(let i=0;i<35*fps;i++){
  if(i%(fps*5)===0)console.log(i/fps,"seconds");
  if(!enc.stdin.write(await frame(i/fps)))await once(enc.stdin,"drain");
 }
 enc.stdin.end();assert.equal((await done)[0],0);
 fs.renameSync(output+"history.mp4","film/code-history.mp4");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
