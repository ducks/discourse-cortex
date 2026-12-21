<script>
 import {onMount} from "svelte";
 import "@fontsource-variable/manrope";
 import {network} from "../network.js";
 let canvas, render, points=[], graph=$state.raw({nodes:[],edges:[]}), hits=$state.raw([]), selected=$state(0);
 let angle=0, drag, reduced=$state(false), message=$state("Connecting…"), token="", query=$state(""), start=0,busy=$state(false);
 async function fetchData(path,body=""){
   const res=await fetch("/"+path,{method:"POST",headers:{"X-Cortex":token},body});
   if(!res.ok) throw Error(await res.text());
   return res.json();
 }
 let watch="", timer, stopped=false, activeQuery="", live=$state("");
 function refresh(){return load(!!activeQuery,activeQuery)}
 function schedule(delay){
   clearTimeout(timer);
   if(!stopped && watch && !document.hidden)timer=setTimeout(check,delay);
 }
 async function check(){
   const id=watch;
   if(!id || busy || document.hidden)return;
   try{
     const state=await fetchData("changes",id);
     if(id!==watch || stopped)return;
     if(state.changed)return load(!!activeQuery,activeQuery);
     live=state.fallback?"Periodic refresh":"Live";
     schedule(state.fallback?15000:3000);
   }catch{
     if(id===watch && !stopped)load(!!activeQuery,activeQuery);
   }
 }
 async function load(search=false,text=query){
   if(busy)return;
   const reconnect=!!watch;
   watch="";clearTimeout(timer);
   activeQuery=search?text:"";
   busy=true;hits=[];graph={nodes:[],edges:[]};render=null;points=[];selected=0;
   message="Reading visible topics…";
   try{
    const {graph:next,result}=search?await fetchData("search",text):{graph:await fetchData("graph")};
    graph=next;hits=result?.hits||[];
    watch=next.watch||"";
    live=watch?"Connecting…":"";
    schedule(3000);
    message=result?.status==="conflict"?"Conflicting memories excluded":search&&!hits.length?"No matching memories":graph.nodes.length+" topics  /  "+graph.edges.length+" links";
    render=network(graph);start=performance.now();
   }catch(e){
    message=e.message;
    if(reconnect&&!stopped){
      live="Reconnecting";
      watch="retry";
      if(!document.hidden)timer=setTimeout(()=>load(!!activeQuery,activeQuery),15000);
    }
   }
   finally{busy=false}
 }
 onMount(()=>{
   token=location.hash.slice(1);history.replaceState(null,"","/");
   reduced=matchMedia("(prefers-reduced-motion: reduce)").matches;
   let raf;
   function draw(now){
    const c=canvas.getContext("2d");
    c.clearRect(0,0,1440,960);
    if(render)points=render(c,{x:720,y:480,scale:1,time:reduced?0:now/1000,angle,selected,hits,elapsed:hits.length?(reduced?5:(now-start)/1000):-1});
    raf=requestAnimationFrame(draw)
   }
   function resume(){
    if(document.hidden){clearTimeout(timer);return}
    if(watch&&!busy)refresh();
   }
   window.addEventListener("focus",resume);
   window.addEventListener("online",resume);
   document.addEventListener("visibilitychange",resume);
   load();raf=requestAnimationFrame(draw);
   return ()=>{
    stopped=true;clearTimeout(timer);cancelAnimationFrame(raf);
    window.removeEventListener("focus",resume);
    window.removeEventListener("online",resume);
    document.removeEventListener("visibilitychange",resume);
   }
 });
 function move(e){
   if(drag){angle=drag.angle+(e.clientX-drag.x)*.008;return}
   const bounds=canvas.getBoundingClientRect();
   const x=(e.clientX-bounds.left)*1440/bounds.width,y=(e.clientY-bounds.top)*960/bounds.height;
   const point=points.find(p=>Math.hypot(p.x-x,p.y-y)<30);
   if(point)selected=point.id
 }
</script>
<svelte:head><title>Cortex / Discourse</title></svelte:head>
<header><h1>Cortex <small>/ Discourse</small></h1>{#if live}<small>{live}</small>{/if}<button disabled={busy} onclick={refresh}>Refresh</button></header>
<main>
<section>
<canvas bind:this={canvas} width="1440" height="960" aria-label="Topic graph. Use the topic list below to select a node."
 onpointerdown={e=>{move(e);drag={angle,x:e.clientX};canvas.setPointerCapture(e.pointerId)}} onpointermove={move} onpointerup={()=>drag=null} onpointercancel={()=>drag=null}></canvas>
<p role="status">{message}</p>
<details open={reduced}><summary>Topics</summary>{#each graph.nodes as n}
<button aria-pressed={selected===n.topicId} onclick={()=>selected=n.topicId}>{n.title}</button>
{/each}</details>
</section>
<aside>
<form onsubmit={e=>{e.preventDefault();load(true)}}>
<label for="q">Recall</label><input id="q" required maxlength="4096" placeholder="Ask about a project" bind:value={query}>
<button disabled={busy}>Search graph</button>
</form>
{#each graph.nodes.filter(n=>n.topicId===selected) as n}
<h2>{n.title}</h2>
{#each graph.edges.filter(e=>e.source===selected) as e}
<p>{e.relation.replace('_',' ')} → {graph.nodes.find(m=>m.topicId===e.target)?.title} · ×{e.weight}{#if e.reasons}<br><small>{e.reasons.join(" · ")}</small>{/if}</p>
{/each}
{/each}
{#each hits as hit}
<article><small>Activation {hit.score.toFixed(3)}</small>
<p>{hit.excerpt}</p><a href={hit.url} target="_blank" rel="noreferrer">Topic {hit.topicId} / post #{hit.postNumber} ↗</a>
</article>
{/each}
</aside></main>
<style>
 :global(body){margin:0;background:#06111a;color:#f5f5f0;font:16px "Manrope Variable",sans-serif}
 header,main{display:flex;align-items:center;justify-content:space-between;padding:0 4vw;gap:2vw}
 header{border-bottom:1px solid #345163}main{align-items:start}section{flex:1;min-width:0}
 canvas{display:block;width:100%;touch-action:none;cursor:grab}
 aside{width:min(33vw,410px);background:#0c1d2a;padding:24px;margin:32px 0;border-radius:18px}
 input,button{border:1px solid #365766;background:#0c202c;padding:12px;color:white;border-radius:9px;font:inherit;margin:4px;cursor:pointer}
 input{width:100%;box-sizing:border-box;margin:12px 0;cursor:text}
 label{font-size:26px;font-weight:800}article{margin-top:22px;border-top:1px solid #304757;padding-top:16px}
 button[aria-pressed=true],form button{background:#85ffdc;color:#06111a}a,small{color:#85ffdc}small{font-size:15px;letter-spacing:1px}
 @media(max-width:760px){main{display:block}aside{width:auto}}
</style>
