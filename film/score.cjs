// Stereo score at 120 BPM. One beat every half second.
const fs=require("fs"),R=48000,N=43*R,out=new Float32Array(N*2),bus=new Float32Array(N*2);
const sin=Math.sin,pi=2*Math.PI,exp=Math.exp;
let state=97531;
const noise=()=>((state=state*16807%2147483647)/1073741823.5-1);
const hz=midi=>440*2**((midi-69)/12);
function play(at,len,pan,gain,wave,send=0){
 const off=Math.round(at*R),L=Math.sqrt((1-pan)*.5)*gain,H=Math.sqrt((1+pan)*.5)*gain;
 for(let i=0;i<Math.min(len*R,N-off);i++){
 const t=i/R,v=wave(t)*Math.min(1,(len-t)*80),n=(off+i)*2;
 out[n]+=L*v;out[n+1]+=H*v;
 bus[n]+=v*L*send;bus[n+1]+=v*H*send
 }
}
function bell(t,m,g=.075,pan=0,tail=.44){
 const f=pi*hz(m);
 play(t,tail*6,pan,g,u=>(1-exp(-440*u))*exp(-u/tail)*(sin(f*u+1.5*sin(f*2*u)*exp(-u*26))+.17*sin(f*2.003*u)+.08*sin(f*3.01*u)),.44)
}
function pad(t,m,pan,g,len){
 const f=pi*hz(m);
 play(t,len,pan,g,u=>sin(Math.PI*u/len)**1.7*(sin(f*u)+.55*sin(f*1.003*u)+.19*sin(f*2*u)),.32)
}
function kick(t,g){play(t,.48,0,g,u=>(1-exp(-450*u))*sin(pi*(48*u+1.8*(1-exp(-45*u))))*exp(-11*u))}
function tap(t,g=.045){
 play(t,.065,noise()*.5,g,u=>exp(-104*u)*(.7*noise()+sin(pi*(890*u+2*(1-exp(-80*u))))),.12)
}
function air(t,g){
 let a=0,b=0;
 play(t-.67,1.1,noise()*.4,g,u=>{a+=.13*(noise()-a);b+=.025*(a-b);return (a-b)*exp(-((u-.67)**2)/.065)},.36)
}
const chords=[
 [38,57,62,64,66,69],[35,54,57,61,62,66],[31,55,59,62,66,69],[33,52,57,59,62,64],
 [38,57,61,64,66,69],[42,54,57,61,64,69],[31,55,59,62,66,71],[35,54,57,62,66,69],
 [33,52,57,61,64,71],[31,55,59,62,66,69],[30,54,57,61,64,69],[35,54,57,61,62,66],
 [33,52,57,59,62,64],[38,57,62,64,66,69],[42,54,57,61,64,69],[31,55,59,62,66,71],
 [33,52,57,59,62,64],[35,54,57,62,66,69],[31,55,59,62,66,69],[33,52,57,61,64,71],[38,57,62,64,66,69]
];
for(const [i,notes] of chords.entries()){
 const at=i*2+1,drums=i>=2&&i<8||i>=13&&i<19;
 const quiet=i>=8&&i<=12;
 notes.slice(1).forEach((n,j)=>pad(at-.92,n,(j%2?1:-1)*.27*(j%3+1),quiet?.014:.024,i===20?4:3.8));
 const f=pi*hz(notes[0]);
 play(at,2.2,0,quiet?.065:.115,t=>(1-exp(-18*t))*exp(-1.6*t)*(sin(f*t)+.25*sin(f*2*t)),.07);
 if(drums){
  kick(at,.19);kick(at+1,.14);
  if(i%2)kick(at+1.75,.08);
  for(let j=0;j<8;j++){
   const k=[1,3,2,4,5,3,2,4][j];
   bell(at+.25*j,notes[k]+(j===4?12:0),j%2?.018:.049,sin(j*2+i)*.59,.21);
   let prev=0;
   play(at+.25*j,.13,noise()*.4,j%2?.026:.013,t=>{const n=noise();const y=n-prev;prev=n;return y*exp(-54*t)})
  }
  for(const j of [.5,1.5]){tap(at+j,.049);tap(at+j+.012,.032)}
 }else if(i<8||i>=19){
  bell(at,notes[2],.079,-.4,.78);bell(at+.75,notes[4],.075,.4,.63)
 }
}
bell(.01,78,.081,-.25,1.1);bell(.5,81,.066,.4,.93)
for(const t of [5,9,17.5,24,27,35.5,38.5])air(t,.092)
for(const t of [9,18.65,19.55,27])for(let i=0;i<10;i++)tap(t+i*(t<18||t>26?.15:.071),.034+noise()*.012)
for(const t of [11.1,29.1]){
 [69,73,76,81].forEach((n,i)=>bell(t+[0,.95,1.9,2.55][i],n,.08,(i-1.5)*.24,.5))
}
tap(21.32,.16);bell(21.62,74,.085);bell(21.86,81,.064);
bell(24.28,57,.12,0,1);bell(25,69,.093,0,1);
bell(38.66,69,.08);bell(39,74,.11,.1,1.2);bell(39.5,81,.071,-.4,.97);
for(const delay of [.375,.187,.263,.421,.083,.139]){
 const step=Math.round(delay*R)*2;let a=0,b=0;
 for(let n=step;n<N*2;n+=2){
 a+=.35*(bus[n-step+1]-a);b+=.35*(bus[n-step]-b);
 out[n]+=a*.27;out[n+1]+=b*.27;bus[n]+=a*.14;bus[n+1]+=b*.14
 }
}
for(let n=0;n<out.length;n++)out[n]=Math.tanh(1.8*out[n])*Math.min(1,n/(R*.01),(out.length-n)/(R*3.2));
fs.writeFileSync("film/tmp/score.f32",Buffer.from(out.buffer))
