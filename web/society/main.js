import {mount} from "svelte";
import Society from "./Society.svelte";
import Live from "./Live.svelte";
const target=document.getElementById("app");
const data=__SOCIETY__;
if(data.live)mount(Live,{target,props:{replication:data.replication}});
else mount(Society,{target,props:{data}});
