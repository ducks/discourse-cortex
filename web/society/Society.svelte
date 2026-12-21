<script>
 import {onDestroy,onMount} from "svelte";
 const {data}=$props();
 const seed=$derived(data.seed);
 const rounds=$derived(data.rounds);
 let replicate=$state(false);
 const batch=$derived(replicate?data.replication:data);
 const summary=$derived(batch.summary);
 const runs=$derived(batch.runs);
 const names=["Ash","Bea","Cal","Dee","Eli","Flo","Gus","Ivy","Jay","Kit","Lux","Max"];
 const descriptions=[
  "Adaptive players flip a fair coin every round.",
  "Players remember only how this partner treated them.",
  "Players see how this partner treated everyone.",
  "Players weight reports through two hops of trust."
 ];
 const labels=["No memory","Individual","Shared","Cortex graph"];
 const pct=x=>(100*x).toFixed(1)+"%";
 const action=x=>x?"Cooperate":"Defect";
 const hue=x=>x?"#69efc1":"#ff956d";
 const strategy=i=>i<2?"Always cooperates":i<4?"Always defects":"Adaptive";
 const positions=names.map((_,i)=>{
  const t=i*Math.PI/6-Math.PI/2;
  return {x:300+209*Math.cos(t),y:214+159*Math.sin(t)};
 });
 let tick=$state(0),mode=$state(2),agent=$state(6),timer,playing=$state(false),help;
 const current=$derived(data.live?rounds.length-1:tick);
 const round=$derived(rounds[current]);
 const frame=$derived(round.worlds[mode]);
 const partner=$derived(round.partner[agent]);
 const meetings=$derived(rounds.slice(0,current).filter(r=>r.partner[agent]===partner));
 const ties=$derived(bonds(current,mode));
 const chance=$derived(frame.chance[agent]);
 const matchups=$derived(round.partner.map((j,i)=>[i,j]).filter(([i,j])=>i<j));
 function bonds(t,m){
  const map=new Map();
  for(const r of rounds.slice(0,t+1)){
   r.partner.forEach((j,i)=>{
    if(i>=j)return;
    const k=i*12+j,a=r.worlds[m].actions;
    const tie=map.get(k)||{i,j,count:0,mutual:true};
    tie.count++;
    tie.mutual=tie.mutual&&a[i]&&a[j];
    map.set(k,tie);
   });
  }
  return [...map.values()].filter(e=>e.count>=2&&e.mutual);
 }
 function stop(){clearInterval(timer);playing=false}
 function play(){
  if(playing)return stop();
  if(tick===rounds.length-1)tick=0;
  playing=true;
  timer=setInterval(()=>{tick++;if(tick===rounds.length-1)stop()},1250);
 }
 function pick(i){agent=i;stop()}
 function score(i,t){return rounds[t].worlds[mode].points[i]-(t?rounds[t-1].worlds[mode].points[i]:0)}
 onMount(()=>{tick=data.live?23:Math.min(18,rounds.length-1)});
 onDestroy(stop);
</script>

<main>
 <nav><div class="logo"><svg width="34" height="34" viewBox="0 0 36 36" aria-hidden="true"><path d="M8 9L27 17L10 28Z" stroke="#968dff" stroke-width="3" fill="none"/><g fill="#b5affe"><circle cx="8" cy="9" r="6"/><circle cx="10" cy="28" r="6"/></g><circle cx="27" cy="17" r="7" fill="#69efc1"/></svg>Cortex <span>Common Ground</span></div>
 <button class="guide" onclick={()=>{stop();help.showModal()}}>How it works <b>?</b></button></nav>
 <header><div><h1>Does memory change cooperation?</h1><p>12 agents play a repeated prisoner’s dilemma. Switch what they remember and follow the same encounters.</p></div></header>
 <div class="layout">
  <section class="arena">
   <div class="switch">
   {#each labels as label,m}
    <button aria-pressed={mode===m} onclick={()=>mode=m}>{label}</button>
   {/each}
   </div>
   <div class="caption">{descriptions[mode]}</div>
   <div class="stage">
    <svg viewBox="0 0 600 428" aria-label="Agent matchups. Select an agent to inspect its choice.">
     <ellipse cx="300" cy="214" rx="209" ry="159" fill="none" stroke="#555977" stroke-dasharray="2 7"/>
     <ellipse cx="300" cy="214" rx="161" ry="118" fill="none" stroke="#282d47"/>
     {#each ties as tie}
      <path d={'M'+positions[tie.i].x+','+positions[tie.i].y+' Q300,214 '+positions[tie.j].x+','+positions[tie.j].y} fill="none" stroke="#9c94f9" stroke-width="2" opacity=".65" stroke-dasharray="5 5"/>
     {/each}
     {#each matchups as [i,j]}
      {#each [i,j] as id}
       <line x1={positions[id].x} y1={positions[id].y} x2={(positions[i].x+positions[j].x)/2} y2={(positions[i].y+positions[j].y)/2} stroke={hue(frame.actions[id])} stroke-width={agent===i||agent===j?4:2.2} opacity={agent===i||agent===j?1:.55}/>
      {/each}
     {/each}
     {#each positions as pos,i}
      <g transform={'translate('+pos.x+' '+pos.y+')'} role="button" aria-label={names[i]+", "+action(frame.actions[i])} tabindex="0" onclick={()=>pick(i)} onkeydown={e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();pick(i)}}}>
       {#if i===agent || i===partner}<circle r="29" stroke={i===agent?"#fff":hue(frame.actions[i])} stroke-width="2" stroke-dasharray={i===agent?"0":"3 4"} fill="none"/>{/if}
       <circle class="node" r="22" fill={hue(frame.actions[i])} stroke="#101425" stroke-width="3"/>
       <text font-size="15" font-weight="800" fill="#101425" text-anchor="middle" y="5">{names[i]}</text>
       <text font-size="13" font-weight="700" fill="#c6cae0" text-anchor="middle" y={pos.y<180?-34:43}>{frame.points[i]} pts</text>
      </g>
     {/each}
    </svg>
   </div>
   <div class="legend"><span><i></i>Cooperate</span><span><i></i>Defect</span><span><i></i>Repeat partners¹</span></div>
   <div class="transport">
    {#if data.live}<strong>Live · Round {current+1} / 24 · Confirmed by Discourse</strong>{:else}
    <button class="play" onclick={play}>{playing?"Ⅱ Pause":tick===rounds.length-1?"↻ Replay":"▶ Play"}</button>
    <input aria-label="Round" type="range" min="0" max={rounds.length-1} bind:value={tick} oninput={stop}/>
    <strong>Round {current+1} / {rounds.length}</strong>{/if}
   </div>
  </section>
  <div class="rail">
   <section>
    <div class="line"><h2>Round {current+1}</h2><small>SEED {seed}</small></div>
    <div class="stats">
     <div><strong>{frame.actions.filter(Boolean).length}<em>/12</em></strong>cooperated</div>
     <div><strong>{matchups.filter(([i,j])=>frame.actions[i]&&frame.actions[j]).length}<em>/6</em></strong>mutual pairs</div>
     <div><strong>{ties.length}</strong>repeat pairs¹</div>
    </div>
    <div class="bars" aria-label="Cooperation by round">
     {#each rounds as r,t}
      <button disabled={!!data.live} aria-label={'Round '+(t+1)} title={'Round '+(t+1)+' · '+pct(r.worlds[mode].cooperation)} class={{selected:t===current,future:t>current}} onclick={()=>{stop();tick=t}} style:height={Math.max(4,100*r.worlds[mode].cooperation)+'%'}></button>
     {/each}
    </div>
    <p class="muted">Cooperation by round · {round.topic?'Discourse topic #'+round.topic:'Local simulation'}</p>
   </section>
   <section class="inspector">
    <div class="line"><h2>{names[agent]} meets {names[partner]}</h2><small>{strategy(agent)}</small></div>
    <div class="pair">
     {#each [agent,partner] as i}
      <button style:color={hue(frame.actions[i])} onclick={()=>pick(i)}>{names[i]} · {action(frame.actions[i])}<br/><b>+{score(i,current)} pts</b></button>
     {/each}
    </div>
    {#if agent>=4}
     <p>{names[agent]} cooperates when the draw is below the estimated chance. The same draw is used in all four worlds.</p>
     <div class="line"><strong>Chance {pct(chance)}</strong><span>Draw {round.draw[agent].toFixed(3)}</span></div>
     <div class="meter"><div style:width={100*chance+'%'}></div><b style:left={100*round.draw[agent]+'%'}></b></div>
    {:else}<p>{names[agent]} has a fixed strategy. Memory and the random draw cannot change this choice.</p>{/if}
    <p class="muted">{meetings.length? 'Earlier meetings: '+meetings.length+'. '+names[partner]+' cooperated '+meetings.filter(r=>r.worlds[mode].actions[partner]).length+' times.':'Their first meeting in this run.'}</p>
    <div class="choices">{#each labels as label,m}<button class={{chosen:m===mode}} onclick={()=>mode=m}><span>{label}</span><b style:color={hue(round.worlds[m].actions[agent])}>{action(round.worlds[m].actions[agent])}</b></button>{/each}</div>
   </section>
  </div>
 </div>
 {#if !data.live}
 <section class="results">
  <div class="line"><h2>Across {runs} matched seeds</h2>
   <div class="batches">
    <button aria-pressed={!replicate} onclick={()=>replicate=false}>First run · {data.runs}</button>
    <button aria-pressed={replicate} onclick={()=>replicate=true}>Replication · {data.replication.runs}</button>
   </div>
  </div>
  <p class="muted">Seeds {batch.seed} to {batch.seed+runs-1} · {rounds.length} rounds each. The replay above stays on seed {seed}.</p>
  <div class="scroll"><table>
   <thead><tr><th>Memory</th><th>Cooperation</th><th>Change vs none²</th><th>Points / turn</th><th>Gini</th><th>Repeat pairs¹</th><th>Round swing</th></tr></thead>
   <tbody>{#each summary as s,m}<tr class={{chosen:m===mode}}><td><button onclick={()=>mode=m}>{labels[m]}</button></td>
    <td>{pct(s.cooperation)}</td><td>{m===0?'Baseline':(s.delta*100).toFixed(2)+' ± '+(s.margin*100).toFixed(2)}</td>
    <td>{s.payoff.toFixed(2)}</td><td>{s.gini.toFixed(3)}</td><td>{s.bonds.toFixed(2)}</td><td>{pct(s.swing)}</td></tr>{/each}</tbody>
  </table></div>
  <p class="muted">¹ Pairs who met at least twice and both cooperated every time. ² Percentage points with an approximate 95% interval across paired seeds. These are simulated agents.</p>
 </section>
{/if}
</main>
<dialog bind:this={help}>
 <div class="line"><h2>Rules of the experiment</h2><button onclick={()=>help.close()}>Close ×</button></div>
 <p>Players get new random partners each round. Both choose simultaneously. Two always cooperate, two always defect, and eight adapt. All four histories use identical pairings and draws.</p>
 <p>Two cooperators get 3 points each. Two defectors get 1 each. A lone defector gets 5 and their partner gets 0. Scores do not affect future choices.</p>
 <p>Adaptive players start at 50%. Each uses the partner’s weighted past cooperation count plus one, divided by the weighted meeting count plus two. No memory ignores all history. Individual uses direct meetings. Shared uses all reports equally.</p>
 <p>Cortex starts with the player’s own reports and adds weight through two hops. Trust points toward people who have cooperated with you. Each hop passes 40% of the weight, split by past cooperative acts.</p>
 <p>Each solid line is one encounter. Its two colors show the choices. Dashed lines track pairs that have always cooperated in at least two meetings. Select a name to inspect the decision. The Gini measures score inequality. Round swing is the mean absolute change in cooperation between rounds.</p>
 {#if data.live}<p>This run is in progress. The first seed is read back from Discourse each round.</p>{:else}
 <p>{rounds[0].topic?'The first seed was written to a private Discourse test site and read back after every round. Remaining seeds ran locally.':'This export was computed locally.'} This page replays a completed experiment offline. It makes no predictions about people.</p>{/if}
</dialog>
<style>
 :global(*){box-sizing:border-box}
 :global(body){background:#0b0e19;color:#f5f5ff;margin:0;font:15px Manrope,sans-serif;font-variant-numeric:tabular-nums}
 main{width:min(1200px,93%);margin:auto;padding:0 0 36px}
 button{font:inherit;cursor:pointer;color:inherit;background:none;border:none;padding:0;font-weight:700}
 button:focus-visible,input:focus-visible{outline:2px solid white;outline-offset:3px}
 nav,.logo,.line,.stats,.legend,.transport,.legend span{display:flex;align-items:center}
 nav,.line,.stats{justify-content:space-between;gap:10px}
 nav{height:67px;border-bottom:1px solid #2b3043}
 .logo{gap:9px;font-size:22px;font-weight:800;letter-spacing:-.8px}
 .logo span{font-size:15px;color:#bab5f7;letter-spacing:0;border-left:1px solid #41435e;margin-left:8px;padding-left:15px}
 .guide{font-size:14px}.guide b{display:inline-grid;place-items:center;border:1px solid #737996;border-radius:50%;width:22px;height:22px;margin-left:5px}
 header{padding:24px 0}
 h1,h2,p{margin:0}
 h1{font-size:clamp(32px,4vw,54px);line-height:1.12;letter-spacing:-.057em}
 h2{font-size:21px;letter-spacing:-.7px}
 header p{font-size:16px;margin-top:9px}
 p{color:#c6cadf;line-height:1.6}
 .layout{display:grid;grid-template-columns:1.45fr 1fr;gap:18px}
 section,dialog{background:#141829;border-radius:22px;border:1px solid #2c324a;padding:22px;color:inherit;min-width:0}
 .rail{display:flex;flex-direction:column;gap:18px;min-width:0}
 .inspector{flex:1}
 .arena{display:flex;flex-direction:column;background:radial-gradient(ellipse at 48% 50%,#222545,#131728 71%)}
 .switch,.choices{display:grid;grid-template-columns:repeat(4,1fr);gap:4px}
 .switch{background:#0d1120;padding:5px;border-radius:14px}
 .switch button{font-size:14px;color:#b3b8d3;padding:11px 2px;border-radius:10px}
 .switch button:hover,.choices button:hover{background:#303454}
 .switch button[aria-pressed=true],.play{background:#b9b3ff;color:#191732}
 .caption{margin:15px 0 1px;text-align:center;color:#cccde6;font-size:14px}
 .stage{flex:1;display:grid;place-items:center}
 .stage svg{width:100%;max-height:475px;overflow:visible}
 g{cursor:pointer;outline:none}
 g:focus .node,g:hover .node{stroke:white}
 .legend{justify-content:center;gap:22px;flex-wrap:wrap;font-size:13px;color:#d1d4ee;margin:8px 0 20px}
 .legend span{gap:7px}
 i{background:#69efc1;border-radius:50%;width:10px;height:10px}
 .legend span:nth-child(2) i{background:#ff956d}
 .legend span:last-child i{width:20px;height:0;border-top:2px dashed #a39bfc;background:none;border-radius:0}
 .transport{gap:14px;padding-top:17px;border-top:1px solid #31364e;font-size:14px}
 .play{font-weight:800;border-radius:24px;width:100px;padding:11px 0}
 input{accent-color:#b8afff;flex:1;min-width:40px;cursor:pointer}
 small{font-size:12px;letter-spacing:1px;color:#bfbbf5;font-weight:700}
 .stats{margin:16px 0 4px;align-items:start}
 .stats div,.muted,.choices span{font-size:13px;color:#acb3cf}
 .stats strong{display:block;color:white;font-size:32px;line-height:1.15;margin-bottom:3px}
 em{font-size:17px;font-style:normal;color:#8e98bb}
 .bars{display:flex;align-items:end;height:61px;gap:4px;margin:10px 0}
 .bars button{flex:1;background:#7771be;border-radius:4px 4px 1px 1px}
 .bars button.future{background:#393c60}.bars button.selected,.bars button:hover{background:#6bedbe}
 .pair{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin:17px 0}
 .pair button{background:#0e1220;padding:12px;border-radius:11px;line-height:1.6;text-align:left;font-size:14px}
 .pair b{color:white;font-size:18px}
 .inspector p{margin:14px 0}.inspector .line span{color:#b7bed8}
 .meter{height:9px;border-radius:10px;background:#593d43;margin:12px 0;position:relative}
 .meter div{height:100%;background:#69efc1;border-radius:10px}
 .meter b{position:absolute;top:-5px;width:3px;height:19px;background:white;box-shadow:0 0 3px #101220}
 .choices{border-top:1px solid #343952;padding-top:13px}
 .choices button{padding:9px 1px;font-size:12px;line-height:1.8;border-radius:8px}
 .choices span{display:block;font-size:12px}
 .chosen{background:#282943}
 .batches{display:flex;background:#0d1120;padding:5px;border-radius:12px}
 .batches button{font-size:13px;padding:7px 11px;border-radius:9px}
 .batches button[aria-pressed=true]{background:#353452;color:#cfcbff}
 .results{margin-top:18px}.results p{margin-top:9px}
 table{width:100%;text-align:right;font-size:14px;border-collapse:collapse;white-space:nowrap}
 .scroll{overflow:auto;margin-top:12px}
 td,th{padding:11px 13px;border-bottom:1px solid #333950}
 th{color:#bdbfdf;font-size:13px}th:first-child,td:first-child{text-align:left}
 dialog{width:min(600px,93%);max-height:90vh}
 dialog p{margin-top:14px}
 dialog::backdrop{background:#080916cf}
 @media(max-width:950px){.layout{grid-template-columns:1fr}.rail{display:grid;grid-template-columns:1fr 1fr}.choices{grid-template-columns:1fr 1fr}}
 @media(max-width:730px){.rail{display:flex}section{padding:14px}.logo{font-size:19px}.logo span{font-size:12px;margin:0;padding-left:8px}.guide{font-size:12px}.switch button{font-size:12px}.legend{gap:10px;font-size:11px}.transport{gap:6px;font-size:12px}.play{width:78px}.caption{font-size:12px}.stage{margin:12px -12px}.line{flex-wrap:wrap}.choices{grid-template-columns:repeat(2,1fr)}}
</style>
