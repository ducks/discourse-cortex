import {network,text,box,line,glow,disk,smooth,clamp} from "../web/src/network.js";
const {before,after}=window.audit;
const world=[network(before.graph,true),network(after.graph,true)];
const paper="#fbfaf5",dark="#06111a",cool="#85ffdc",hot="#ffae78",dim="#a5baca";
const W=1920,H=1080,c=document.querySelector('canvas').getContext('2d',{alpha:false});
const art={},tau=2*Math.PI;
const mix=(a,b,t)=>a+(b-a)*t;
const mono=(s,x,y,size=22,color=dim,align="left")=>text(c,s,x,y,size,color,500,"Plex",align);
const big=(s,x,y,size=50,color=paper,align="left")=>text(c,s,x,y,size,color,750,"Manrope",align);
const ease=(t,start,end)=>smooth((t-start)/(end-start));
function alpha(v,fn){if(v<=0)return;c.save();c.globalAlpha*=clamp(v);fn();c.restore()}
function transform(x,y,s,fn){c.save();c.translate(x,y);c.scale(s,s);fn();c.restore()}
function mark(x,y,k,color){
 transform(x,y,k,()=>{
 for(let j=0;j<3;j++){
  c.rotate(tau/3);c.strokeStyle=color;c.lineWidth=3.4;c.beginPath();c.ellipse(0,-8,12,21,0,0,tau);c.stroke()
 }
 disk(c,0,0,4,color)
 })
}
const stars=Array.from({length:620},(_,i)=>[i*718.392%2110,i**1.72*17.9%1130,(i%13)*.1+.35]);
function bg(t){
 c.fillStyle=dark;c.fillRect(0,0,W,H);
 glow(c,635,490,1070,"#11465f",.45);glow(c,1540,970,930,"#30235d",.28);
 for(const [x,y,r] of stars)disk(c,(x+Math.sin(y)*24+t*r*2)%2040-50,y-25,r,"#78bbd453")
}
function header(session,accent){
 mark(97,79,1.05,accent);big("Cortex",148,79,43);
 mono("/   DISCOURSE",321,82,22);
 if(session){
  disk(c,1500,81,6,accent);mono("MCP    /    SESSION  0"+session,1530,82,23,paper)
 }else mono("32 TOPICS    /    53 LINKS",1833,80,23,dim,"right")
 line(c,70,141,1850,141,"#325164",1.5)
}
function typing(str,p,x,y,size,t){
 const sub=str.slice(0,Math.round(str.length*clamp(p)));
 big(sub,x,y,size);
 if(p<1.08)box(c,x+c.measureText(sub).width+6,y-size*.5,3,size,1,cool)
}
function overview(t){
 bg(t);header(0,cool);
 world[0](c,{x:975,y:570,scale:.98,time:t,angle:mix(-1.28,.12,ease(t,-1,4.5)),tilt:Math.sin(t)*.19,labels:t>1});
 alpha(ease(t,.1,.55),()=>{
 box(c,64,891,722,121,18,"#07151ef6","#315363")
 big("Each dot is a forum topic.",102,951,46)
 })
}
function query(t,index){
 const data=index?after:before,accent=index?hot:cool;
 const start=2.1,elapsed=t-start,rate=ease(t,0,2);
 bg(t+index*8);header(index+1,accent);
 const at=elapsed>=0?elapsed:-1;
 world[index](c,{x:624,y:565,scale:.88+rate*.025,time:t+6,angle:.25*Math.cos(t*.5)+index*.12,tilt:-.07*Math.sin(t*.64),hits:data.hits,elapsed:at,accent,labels:at>=0});
 box(c,1216,187,632,816,35,"#0a1926f5","#325264");
 mono("RECALL     /     GRAPH",1266,244,21,accent);
 const q=data.query;
 typing(q,t/1.7,1266,317,39,t);
 line(c,1265,380,1798,380,"#334c60",1.5);
 for(const [i,hit] of data.hits.slice(0,3).entries()){
  const a=ease(elapsed,i*.95,i*.95+.33),y=448+i*99;
  alpha(a,()=>{
   if(i>0)line(c,1286,y-73,1286,y-25,accent+"88",2);
   disk(c,1286,y,15,accent+"22");disk(c,1286,y,7,accent);
   big(data.graph.nodes.find(n=>n.topicId===hit.topicId).title,1328+20*(1-a),y,31);
   mono("#"+hit.topicId,1797,y,24,dim,"right")
  })
 }
 const a=ease(elapsed,2.42,2.94);
 alpha(a,()=>{
 const hit=data.hits[2],city=hit.excerpt.match(/in (\w+)\./)[1];
 box(c,1245,725,572,244,23,index?"#352621":"#103432");
 mono("PRIMARY REGION",1279,771,21,accent);
 text(c,city,1276,864,104,paper,500,"News");
 mono("Topic "+hit.topicId+"    /    Post #"+hit.postNumber,1279,927,23,accent);
 })
 alpha(ease(elapsed,2.3,2.9),()=>{
 mono(index?"SAME QUESTION    /    NEW CITATION":"TWO HOPS    /    NO KEYWORD MATCH ON THE REGION POST",74,988,21,accent);
 })
}
function crop(name,x,y,w,h,srcY=0){
 const img=art[name],s=img.width/1440,sh=1440*h/w;
 c.drawImage(img,0,srcY*s,img.width,sh*s,x,y,w,h);
}
function forum(t,edit=false){
 const f=edit?ease(t,0,1):0;
 const posted=edit&&t>=4.1;
 c.fillStyle="#fcfaf6";c.fillRect(0,0,W,H);
 const sy=posted?123:edit?f*124:0;
 const h=edit?943:846,w=edit?1820:1948+ease(t,0,5)*72;
 const x=(W-w)/2;
 crop(posted?"posted":"open",x,0,w,h,sy);
 if(edit&&!posted){
  const a=clamp((t-1.1)/1.85);
  c.save();
  const k=w/1440;
  const y=(635-sy)*k;
  // Reveal the two lines of the actual filled composer capture.
  c.beginPath();c.rect(x,y,w*clamp(a*2),k*83);c.rect(x,y+83*k,w*clamp((a-.45)*1.82),k*101);c.clip();crop("compose",x,0,w,h,sy);c.restore();
  if(t>2.85)crop("compose",x,0,w,h,sy);
  if(t>2.9){
   const p=ease(t,2.92,3.77);
   const px=mix(1130,x+1255*k,p),py=mix(758,(778-sy)*k,p);
   if(t>3.77){disk(c,px,py,60*ease(t,3.77,4.08),"#54ffe35a")}
   c.save();c.translate(px,py);c.fillStyle="#0c1822";c.strokeStyle="white";c.lineWidth=3;c.beginPath();
   for(const v of [[0,0],[3,37],[12,28],[21,46],[29,42],[20,24],[34,23]])c.lineTo(...v);
   c.closePath();c.fill();c.stroke();c.restore()
  }
 }
 if(!edit){const k=w/1440;const p=ease(t,.6,1.44);if(p>0)line(c,x+619*k,388*k,x+(619+110*p)*k,388*k,"#138578",5)}
 const bottom=posted?905:edit?929:846;
 box(c,0,bottom,W,H-bottom,0,dark);
 if(edit){
  mark(96,1003,.86,hot);big(posted?"The correction is now post #"+after.hits[2].postNumber+".":"A trusted editor replies in Discourse.",157,1004,48);
 }else{
  mark(106,959,1.25,cool);
  big("Can you edit an agent’s memory",185,957,58);
  text(c,"with a forum reply?",1122,967,70,cool,520,"News");
 }
}
function reboot(t){
 bg(t);const s=ease(t,0,1);
 world[1](c,{time:t,x:960,y:540,scale:1.55-.3*s,angle:-1.1+.47*t,labels:false});
 box(c,0,0,W,H,0,"#06111ada");
 mono("SESSION 01  /  CLOSED",960,335,27,dim,"center");
 big("A fresh session.",960,514+20*(1-s),117,paper,"center");
 alpha(ease(t,.65,1.15),()=>big("Same question. No chat history.",960,682,53,hot,"center"))
}
function end(t){
 bg(t);const p=ease(t,.1,1.4);
 const shift=1-ease(t,2.95,3.85);
 world[1](c,{time:t+20,x:mix(960,490,p*shift),y:517,scale:mix(.98,.67,p*shift),angle:.15+.14*t,tilt:.16,hits:after.hits,elapsed:3+t,accent:hot,labels:false});
 if(shift>0){
  const x=mix(2020,987,p*shift);
  c.save();box(c,x,216,858,523,24,paper);c.clip();crop("posted",x,216,858,523);c.restore();
  big("One forum. Two views.",960,923,59,paper,"center")
 }
 const a=ease(t,2.48,3.21);
 alpha(a,()=>{
  box(c,0,0,W,H,0,"#06111adb");
  mark(960,256,1.5,cool);
  big("The entire memory network",960,443,89,paper,"center");
  text(c,"is a Discourse forum.",960,626,129,cool,520,"News","center");
  mono("DISCOURSE CORTEX     /     RUST  +  MCP",960,815,27,dim,"center")
 })
}
const shots=[[0,t=>forum(t)],[5,overview],[9,t=>query(t,0)],[17.5,t=>forum(t,true)],[24,reboot],[27,t=>query(t,1)],[35.5,end]];
window.frame=t=>{
 const [start,draw]=shots.filter(([s])=>s<=t).pop();
 draw(t-start);
 if(t>0){
  const fade=Math.max(...shots.slice(1).map(([s])=>1-clamp(Math.abs(s-t)/.18)),ease(t,42.45,43));
  alpha(fade,()=>box(c,0,0,W,H,0,dark))
 }
};
window.ready=Promise.all(["open","compose","posted"].map(async key=>{
 const img=art[key]=new Image();img.src=window.captures[key];await img.decode()
}).concat(["500 22px Plex","750 50px Manrope","500 70px News"].map(f=>document.fonts.load(f))));
