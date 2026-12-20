import { PerspectiveCamera, Vector3, Euler } from "three";

const tones=["#78edd4","#ffae75","#ae9aff","#84c5ff","#f099bf"];
const tau=Math.PI*2;
export const clamp=x=>Math.min(1,Math.max(0,x));
export function smooth(x){x=clamp(x);return x*x*(3-2*x)}
export function disk(c,x,y,r,fill){
 c.fillStyle=fill;c.beginPath();c.arc(x,y,r,0,tau);c.fill()
}
export function glow(c,x,y,r,color,opacity=1){
 const g=c.createRadialGradient(x,y,0,x,y,r);
 g.addColorStop(0,color);g.addColorStop(.33,color+"55");g.addColorStop(1,color+"00");
 c.save();c.globalAlpha*=opacity;disk(c,x,y,r,g);c.restore()
}
export function line(c,x,y,u,v,color,w=1){
 c.strokeStyle=color;c.lineWidth=w;c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()
}
export function text(c,s,x,y,size,color="#f4f6f5",weight=600,family="Manrope",align="left"){
 c.fillStyle=color;c.font=weight+" "+size+"px "+family;c.textAlign=align;c.textBaseline="middle";c.fillText(s,x,y)
}
export function box(c,x,y,w,h,r,color,border){
 c.beginPath();c.roundRect(x,y,w,h,r);c.fillStyle=color;c.fill();
 if(border){c.lineWidth=1.4;c.strokeStyle=border;c.stroke()}
}
function label(c,s,x,y,tone,strong){
 const size=strong?28:21;
 c.font="700 "+size+"px Manrope";
 const w=c.measureText(s).width+36;
 box(c,x-w/2,y-size*.92,w,size*1.86,12,"#08151df0",tone+(strong?"a6":"38"))
 text(c,s,x,y,size,strong?tone:"#bfd0da",700,"Manrope","center")
}
function clusterColors(graph){
 const byId=new Map(graph.nodes.map(n=>[n.topicId,n.topicId]));
 for(const e of graph.edges){
  const a=byId.get(e.source),b=byId.get(e.target);
  if(a!==b) for(const [id,group] of byId)if(group===b)byId.set(id,a)
 }
 const groups=[...new Set(byId.values())];
 return graph.nodes.map(n=>tones[groups.indexOf(byId.get(n.topicId))%tones.length])
}
// Fixed camera blocking for the recorded 32-topic dataset. Live graphs use the force layout.
const atlas=[[-391,34],[-48,-70],[345,36],[219,231],[-483,-120],[-570,-230],[-343,-205],[-439,-312],[-238,-288],[-589,-50],[-507,293],[-309,304],[-155,222],[-246,87],[52,112],[59,320],[-75,364],[168,53],[-85,95],[333,343],[-248,-52],[-89,-209],[78,-319],[118,-187],[209,-270],[296,-156],[456,-274],[564,-125],[532,37],[357,-322],[509,219],[418,294]];
function layout(graph){
 const points=graph.nodes.map((n,i)=>[Math.cos(i*2.4)*330,Math.sin(i*2.4)*230]);
 const ids=new Map(graph.nodes.map((n,i)=>[n.topicId,i]));
 for(let k=0;k<190;k++){
  const d=points.map(([x,y])=>[-x*.012,-y*.023]);
  function spring(i,j,link){
   const x=points[i][0]-points[j][0],y=points[i][1]-points[j][1],len=Math.hypot(x,y)||1;
   const force=link?(150-len)*.025:18000/(len*len+36);
   for(const [axis,v] of [x,y].entries()){d[i][axis]+=force*v/len;d[j][axis]-=force*v/len}
  }
  for(let i=0;i<points.length;i++)for(let j=0;j<i;j++)spring(i,j,false);
  for(const e of graph.edges)spring(ids.get(e.source),ids.get(e.target),true);
  points.forEach((p,i)=>{p[0]+=d[i][0];p[1]+=d[i][1]})
 }
 const scale=Math.min(2,540/Math.max(1,...points.map(p=>Math.abs(p[0]))),325/Math.max(1,...points.map(p=>Math.abs(p[1]))));
 return points.map(p=>p.map(x=>x*scale));
}
export function network(graph,film=false){
 const camera=new PerspectiveCamera(41,1.5,1,6000);
 camera.position.z=1160;camera.updateMatrixWorld();
 const palette=clusterColors(graph);
 const coords=film?atlas:layout(graph);
 const nodes=graph.nodes.map((n,i)=>({...n,point:new Vector3(coords[i][0],-coords[i][1],Math.sin(i*8.1)*116),tone:film?tones[i<4?0:i<10?3:i<15?0:i<20?1:i<26?2:4]:palette[i]}));
 const byId=new Map(nodes.map(n=>[n.topicId,n]));
 const edges=graph.edges.map((e,i)=>({...e,i,a:byId.get(e.source),b:byId.get(e.target)}));
 return (c,{time=0,x=0,y=0,scale=1,angle=0,tilt=0,hits=[],elapsed=-1,accent="#85ffdc",selected=0,labels=true})=>{
  c.save();c.translate(x,y);c.scale(scale,scale);
  const rotation=new Euler(tilt,angle,0);
  for(const [i,n] of nodes.entries()){
   const v=n.point.clone().applyEuler(rotation).project(camera);
   n.x=v.x*660;n.y=-v.y*440+Math.sin(i+time*.77)*5;
   n.hit=hits.find(h=>h.topicId===n.topicId);
   const trace=n.hit?.components?.activation;
   n.stage=trace?.seed?0:trace?.hops[0]?1:2;
   n.on=n.hit?smooth((elapsed-n.stage*.95)/.36):0
  }
  for(const e of edges){
   const {a,b,i}=e;
   const midX=(a.x+b.x)/2+(b.y-a.y)*.14*Math.sin(i+1);
   const midY=(a.y+b.y)/2+(a.x-b.x)*.14*Math.sin(i+1);
   const point=t=>[(1-t)**2*a.x+2*t*(1-t)*midX+t*t*b.x,(1-t)**2*a.y+2*t*(1-t)*midY+t*t*b.y];
   const contributions=b.hit?.components?.activation?.incoming||[];
   const hop=contributions.findIndex(h=>h[a.topicId]>0);
   const advance=hop===-1?0:clamp((elapsed-hop*.95-.1)/.9);
   const weight=hop>=0?contributions[hop][a.topicId]:0;
   const bright=selected===a.topicId||selected===b.topicId;
   c.strokeStyle=a.tone+(bright?"dd":elapsed<0?"77":"3d");c.lineWidth=bright?2.3:1.25;
   c.beginPath();c.moveTo(a.x,a.y);c.quadraticCurveTo(midX,midY,b.x,b.y);c.stroke();
   disk(c,...point((i*.213+time*.105)%1),2.2,a.tone+"8c");
   if(advance>0){
    const w=2.5+weight*10;
    c.beginPath();c.moveTo(a.x,a.y);
    for(let j=1;j<=42;j++)c.lineTo(...point(j/42*advance));
    c.strokeStyle=accent+"38";c.lineWidth=w*4;c.stroke();
    c.strokeStyle=accent;c.lineWidth=w;c.stroke();
    const [px,py]=point(advance===1?(elapsed*.52-hop*.47)%1:advance);
    glow(c,px,py,36,accent);disk(c,px,py,5,"#ffffff")
   }
  }
  for(const [i,n] of nodes.entries()){
   const active=n.on>0||n.topicId===selected;
   const tone=active?accent:n.tone, r=8+4*Math.sin(i*75)**2+13*n.on;
   c.globalAlpha=elapsed<0||active?1:.57;
   glow(c,n.x,n.y,r*5,tone,.56);
   if(active){
    const t=(time*.55+i*.145)%1;
    c.save();c.globalAlpha*=1-t;c.lineWidth=2;c.strokeStyle=tone;
    c.beginPath();c.arc(n.x,n.y,r+7+t*42,0,tau);c.stroke();c.restore()
   }
   disk(c,n.x,n.y,r+2,tone);disk(c,n.x,n.y,r,"#0d1c2f");
   disk(c,n.x,n.y,r*.7,tone);glow(c,n.x-r*.2,n.y-r*.2,r,"#ffffff",.8);
   c.globalAlpha=1
  }
  if(labels)for(const [i,n] of nodes.entries()){
   const active=n.on>0||n.topicId===selected;
   if(active||elapsed<0&&(film?[0,1,2,6,11,19,22,27].includes(i):nodes.length<14||i%4===0)){
    const offset=film&&i===1?-61:n.y>286?-43:active?62:38;
    label(c,n.title.length>26?n.title.slice(0,25)+"…":n.title,n.x,n.y+offset,active?accent:n.tone,active);
   }
  }
  c.restore();
  return nodes.map(n=>({id:n.topicId,x:x+n.x*scale,y:y+n.y*scale}))
 }
}
