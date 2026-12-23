<script>
 import {onMount} from "svelte";
 import Society from "./Society.svelte";
 const {replication}=$props();
 let data=$state(null),error=$state("");
 onMount(()=>{
  let timer,done=false;
  async function update(){
   try{
    const res=await fetch("/state");
    if(!res.ok)throw Error("Cannot load live run");
    const {rounds,report}=await res.json();
    if(done)return;
    if(report){data={...report,replication};return}
    if(rounds.length && rounds.length!==data?.rounds.length)data={seed:42,rounds,live:true};
    timer=setTimeout(update,1000);
   }catch{error="Live connection lost. Check the runner and reload."}
  }
  update();
  return ()=>{done=true;clearTimeout(timer)};
 });
</script>
{#if error}<p role="alert">{error}</p>
{:else if data}<Society {data}/>
{:else}<p>Waiting for Discourse to confirm the first round…</p>{/if}
<style>p{margin:3em;text-align:center}</style>
