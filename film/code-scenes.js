const canvas=document.querySelector("canvas"),c=canvas.getContext("2d");
const white="#f9f6eb",mint="#6ce8c8",orange="#ffb37e",muted="#a9bdca",sky="#9bc3ff";
const cl=x=>Math.max(0,Math.min(1,x)),ease=x=>1-(1-cl(x))**3;
function box(x,y,w,h,fill="#102330",stroke="#294856",r=21){
 c.beginPath();c.roundRect(x,y,w,h,r);c.fillStyle=fill;c.fill();c.strokeStyle=stroke;c.lineWidth=2;c.stroke()
}
function text(str,x,y,sz,col=white,font="Manrope",weight=650,align="left",max=1550-x){
 c.fillStyle=col;c.textAlign=align;c.textBaseline="middle";
 c.font=weight+" "+sz+"px "+font;
 const w=c.measureText(str).width;
 if(w>max)c.font=weight+" "+Math.floor(sz*max/w)+"px "+font;
 c.fillText(str,x,y)
}
const mono=(s,x,y,z=26,col=mint,max)=>text(s,x,y,z,col,"Plex",500,"left",max);
function node(x,y,col,r=8){
 c.fillStyle=col;c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.fill();
}
function line(x,y,u,v,col,w=2){
 c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.strokeStyle=col;c.lineWidth=w;c.stroke()
}
function flow(x,y,u,v,f,col){
 line(x,y,u,v,"#314b59",3);
 const a=x+(u-x)*cl(f),b=y+(v-y)*cl(f);
 line(x,y,a,b,col,3);node(a,b,col,6);
}
function wrap(s,x,y,z,width,col=white){
 c.font="600 "+z+"px Manrope";let row="";
 for(const word of s.split(" ")){
  if(c.measureText(row+" "+word).width>width){text(row,x,y,z,col,"Manrope",600,"left",width);row="";y+=z*1.35}
  row+=(row?" ":"")+word;
 }
 text(row,x,y,z,col,"Manrope",600,"left",width)
}
function enter(t,delay,draw){
 c.save();const f=ease((t-delay)/.48);c.globalAlpha*=f;c.translate(0,24*(1-f));draw();c.restore()
}
function title(s){text(s,100,195,70,white,"News",560)}
window.draw=t=>{
 c.setTransform(1.2,0,0,1.2,0,0);
 const g=c.createRadialGradient(1220,230,10,960,400,1100);
 g.addColorStop(0,"#102d36");g.addColorStop(1,"#07121c");c.fillStyle=g;c.fillRect(0,0,1600,900);
 for(let i=0;i<50;i++)for(let j=0;j<28;j++)node(i*33,j*33,"#a9dee216",1);
 const times=[0,4,9,15,22,27,32];
 const k=times.findLastIndex(v=>v<=t),a=t-times[k];
 const labels=["THE QUESTION","THE INPUT","GIT BLAME + ARF","CROSS-PROJECT MATCHES","GIT INSPECTION","THE ASSERTIONS","THE TAKEAWAY"];
 mono("CORTEX  /  CODE HISTORY",100,70,24);
 mono(String(k+1).padStart(2,"0")+"   "+labels[k],1040,70,23,muted,460);
 line(100,112,1500,112,"#385260");
 c.save();c.globalAlpha=cl((a+.02)/.24)*cl(((times[k+1]||35)-t)/.2);
 if(k===0){
  text("Where have we solved",100,294,101,white,"News",560);
  text("this before?",100,413,117,mint,"News",560);
  enter(a,.6,()=>text("One line of Rust. Five local repositories.",105,569,42,muted));
  for(let j=0;j<5;j++){
   const x=105+j*282;
   enter(a,.7+j*.12,()=>{node(x+8,710,data.projects[j]==="discourse-cortex"?mint:sky);mono(data.projects[j],x+28,710,24,white,249)})
  }
 }else if(k===1){
  title("Give a fresh process one line.");
  box(100,281,1400,240);
  mono("discourse-cortex  /  src/events.rs",145,339,26,muted);
  box(122,392,1356,86,"#153839","#33645f",10);
  mono("90",146,435,30);mono(data.code,228,435,30,white,1210);
  enter(a,.6,()=>{mono("MCP   /   code_why",106,598);const s='{"value":"'+data.value+'"}';
   mono(s.slice(0,Math.floor(cl((a-.65)/1.6)*s.length)),103,681,43,white);
   text("The five repositories were configured at startup.",105,765,30,muted)})
 }else if(k===2){
  title("Why does this check exist?");
  box(100,286,555,190);mono("GIT  /  BLAME",140,334);mono(data.sha,140,409,44,white);
  flow(655,382,875,382,(a-.25)/.7,mint);
  enter(a,.78,()=>{box(875,286,625,190);mono("ARF  /  SPECIFICATION",915,334);mono("016-refresh",915,409,44,white)});
  enter(a,1.12,()=>{box(100,528,1400,227,"#113335","#32635d");mono("RECORDED RATIONALE",145,576);wrap(data.why,145,649,40,1270)})
 }else if(k===3){
  title("Cortex found two possible matches.");
  box(100,355,478,240);mono("DISCOURSE CORTEX",140,412,25);
  mono("016-refresh",140,487,38,white);
  text("Event delivery",140,547,29,muted);
  for(let j=0;j<2;j++){
   const color=j?sky:orange,y=265+j*255;
   flow(578,475,764,y+104,(a-.15-j*.45)/.68,color);
   enter(a,.65+j*.45,()=>{box(764,y,736,213,j?"#112333":"#2b2827",j?"#325071":"#956a4c");
    mono(j?"02  /  LLM-MUX":"01  /  COMMONS",801,y+48,24,color);
    if(j){text("File edits and retry loops",801,y+110,36);text("No declared implementation commit",801,y+166,26,muted)}
    else{wrap(data.peerWhy,801,y+106,29,657)}
   })
  }
  enter(a,1.7,()=>mono("Shared terms with Commons   /   "+data.terms.join(" · "),103,792,25,orange))
 }else if(k===4){
  title("Follow the Commons commit.");
  mono("git show "+data.peerSha+" -- tests/delivery.py",105,297,34,orange);
  const steps=["Pause a catch-up read.","Revoke the reader’s access.","Let the read finish."];
  for(let j=0;j<3;j++)enter(a,.36+j*.77,()=>{
   const y=404+j*137;
   box(100,y-49,1400,104);mono("0"+(j+1),141,y,30,j===1?orange:mint);
   text(steps[j],250,y,41,j===1?orange:white);
  })
 }else if(k===5){
  title("What is the reader allowed to see?");
  box(100,292,1400,274);
  mono("COMMONS  /  tests/delivery.py",140,349,26,orange);
  data.lines.forEach((s,i)=>{mono(String(144+i),140,428+71*i,26,muted);mono(s,224,428+71*i,26,i?mint:white,1240)});
  enter(a,.7,()=>text("No private items. Then an access-loss notice.",102,683,48));
  mono("ASSERTIONS FROM THE CITED COMMIT",105,774,22,muted)
 }else{
  text("One line in Cortex.",100,302,94,white,"News",560);
  text("A test to borrow from Commons.",100,429,92,mint,"News",560);
  text("Try revoking access mid-refresh.",105,598,46);
  mono("LOCAL GIT   /   ARF   /   MCP",107,737,26,muted)
 }
 c.restore();
 line(100,844,1500,844,"#304856",4);line(100,844,100+1400*t/35,844,mint,4);
 return canvas.toDataURL("image/jpeg",.96).split(",")[1]
}
