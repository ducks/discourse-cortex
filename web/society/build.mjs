import {build} from "vite";
import {svelte} from "@sveltejs/vite-plugin-svelte";
import {readFileSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";

process.chdir(fileURLToPath(new URL("..",import.meta.url)));
const live=process.argv.includes("--live");
const data=live?{live:true}:JSON.parse(readFileSync("../evidence-private/"+(process.argv.includes("--local")?"society-local":"society")+".json","utf8"));
const {seed,runs,summary,rounds}=JSON.parse(readFileSync("../evidence-private/society-replication.json","utf8"));
if(!live && (rounds.length!==data.rounds.length || seed<data.seed+data.runs))throw Error("Expected disjoint matched batches");
data.replication={seed,runs,summary};
const [result]=await build({
 configFile:false,plugins:[svelte()],define:{__SOCIETY__:JSON.stringify(data)},
 build:{write:false,lib:{entry:"society/main.js",name:"Society",formats:["iife"]}}
});
const css=result.output.find(f=>f.fileName.endsWith(".css")).source;
const script=result.output.find(f=>f.type==="chunk").code;
const font="node_modules/@fontsource-variable/manrope/";
const face=readFileSync(font+"files/manrope-latin-wght-normal.woff2").toString("base64");
const html=`<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; ${live?"connect-src 'self';":""} font-src data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'">
<title>Common Ground · Cortex</title>
<style>@font-face{font-family:Manrope;src:url(data:font/woff2;base64,${face})}${css}</style>
<body><div id="app"></div><script>${script.replaceAll("</script","<\\/script")}</script></body></html>
<!-- ${readFileSync(font+"LICENSE","utf8")} -->`;
writeFileSync("../evidence-private/"+(live?"society-live":"society")+".html",html);
