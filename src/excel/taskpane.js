/* TakeoffDesk add-in for Excel (Mac and Windows) — two-way link with the job open in TakeoffDesk */
'use strict';
const $=s=>document.querySelector(s);
const esc=s=>String(s??'').replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
let ITEMS=[],JOB='',ONLINE=false,LINKS={},ADDR={},timer=null;
function toast(m){let t=$('.toast');if(!t){t=document.createElement('div');t.className='toast';document.body.appendChild(t)}t.textContent=m;t.classList.add('on');clearTimeout(t._h);t._h=setTimeout(()=>t.classList.remove('on'),2600)}
async function call(name,args){const r=await fetch('/api/call',{method:'POST',headers:{'Content-Type':'application/json','X-TakeoffDesk-Token':window.TKD_TOKEN},body:JSON.stringify({name,args:args||{}})});
 if(r.status===403){setOnline(false,'TakeoffDesk was restarted — reloading…');setTimeout(()=>location.reload(),1200);throw new Error('reconnect')}
 const j=await r.json();if(j.error)throw new Error(j.error);return j.json!==undefined?j.json:j}
function setOnline(on,msg){ONLINE=on;$('#dot').classList.toggle('on',on);if(msg)$('#job').textContent=msg}
const fmt=(v,d=2)=>typeof v==='number'?v.toLocaleString(undefined,{minimumFractionDigits:0,maximumFractionDigits:d}):String(v??'');
/* ---------- links: each linked cell is a workbook name TKD_xxx; settings map it to an item + field ---------- */
function loadLinks(){try{LINKS=Office.context.document.settings.get('tkdLinks')||{}}catch(e){LINKS={}}}
function saveLinks(){Office.context.document.settings.set('tkdLinks',LINKS);return new Promise(ok=>Office.context.document.settings.saveAsync(()=>ok()))}
const newName=()=>'TKD_'+Date.now().toString(36)+Math.random().toString(36).slice(2,6);
async function addresses(){ADDR={};await Excel.run(async ctx=>{const names=Object.keys(LINKS);const rs=[];for(const n of names){const it=ctx.workbook.names.getItemOrNullObject(n);it.load('name,type');rs.push([n,it])}await ctx.sync();
 const rr=[];for(const [n,it] of rs){if(it.isNullObject){delete LINKS[n];continue}const r=it.getRange();r.load('address');rr.push([n,r])}await ctx.sync();for(const [n,r] of rr)ADDR[n]=r.address});$('#nlinks').textContent=Object.keys(LINKS).length?Object.keys(LINKS).length+' linked cells':''}
function valueFor(item,field){if(!item)return '#not in TakeoffDesk';const f=item.fields||{};if(field in f)return f[field];return '#unknown field'}
const normA=a=>String(a||'').replace(/\$/g,'').replace(/'/g,'').toLowerCase();
async function linkCell(range,item,field){const target=normA(range.sheet+'!'+range.addr);const old=Object.keys(ADDR).filter(n=>normA(ADDR[n])===target);
 if(old.length){await Excel.run(async ctx=>{for(const n of old){delete LINKS[n];delete ADDR[n];const it=ctx.workbook.names.getItemOrNullObject(n);await ctx.sync();if(!it.isNullObject)it.delete()}await ctx.sync()})}
 const n=newName();ADDR[n]=range.sheet+'!'+range.addr;LINKS[n]={id:item.id,name:item.name,field};await Excel.run(async ctx=>{const r=ctx.workbook.worksheets.getItem(range.sheet).getRange(range.addr);ctx.workbook.names.add(n,r,'TakeoffDesk: '+item.name+' · '+field);r.values=[[valueFor(item,field)]];await ctx.sync()})}
async function selected(){let out=null;await Excel.run(async ctx=>{const r=ctx.workbook.getSelectedRange();r.load('address,values,rowIndex,columnIndex,rowCount,columnCount');const ws=r.worksheet;ws.load('name');await ctx.sync();
 const a=r.address.split('!');out={sheet:ws.name,addr:a[a.length-1].split(':')[0].replace(/\$/g,''),full:r.address,value:(r.values[0]||[])[0],row:r.rowIndex,col:r.columnIndex}});return out}
const colL=n=>{let s='';n++;while(n>0){const m=(n-1)%26;s=String.fromCharCode(65+m)+s;n=Math.floor((n-1)/26)}return s};
/* ---------- refresh ---------- */
async function refresh(quiet){if(!ONLINE)return;const names=Object.keys(LINKS);if(!names.length){if(!quiet)toast('No linked cells yet');return}
 const vals=await call('xl_values',{links:names.map(n=>({id:LINKS[n].id,name:LINKS[n].name,field:LINKS[n].field}))});let changed=0;
 await Excel.run(async ctx=>{const pend=[];names.forEach((n,i)=>{const it=ctx.workbook.names.getItemOrNullObject(n);pend.push([n,it,vals.values[i]])});await ctx.sync();
  const rs=[];for(const [n,it,v] of pend){if(it.isNullObject){delete LINKS[n];continue}const r=it.getRange();r.load('values');rs.push([r,v])}await ctx.sync();
  for(const [r,v] of rs){const nv=v&&v.err?'#'+v.err:v.v;if((r.values[0]||[])[0]!==nv){r.values=[[nv]];changed++}}await ctx.sync()});
 if(!quiet)toast(changed?changed+' cells updated':'Everything is up to date');if(changed)await saveLinks()}
/* ---------- items list ---------- */
async function loadItems(){try{const r=await call('xl_items');ITEMS=r.items||[];JOB=r.job||'';setOnline(true,(JOB||'Untitled job')+' · '+ITEMS.length+' items');renderList()}catch(e){if(e.message!=='reconnect')setOnline(false,'Open TakeoffDesk on this computer')}}
function renderList(){const q=$('#q').value.trim().toLowerCase();const host=$('#list');const its=ITEMS.filter(i=>!q||i.name.toLowerCase().includes(q)||(i.folder||'').toLowerCase().includes(q));
 if(!its.length){host.innerHTML='<p class="mute pad">'+(ITEMS.length?'No item matches':'No takeoff items in this job yet')+'</p>';return}
 const groups={};for(const i of its)(groups[i.folder||'General']=groups[i.folder||'General']||[]).push(i);
 host.innerHTML=Object.keys(groups).map(g=>`<div class="grp">${esc(g)}</div>`+groups[g].map(i=>`<div class="it" data-id="${esc(i.id)}" title="Link to the selected cell"><i style="background:${esc(i.color)}"></i><span class="nm">${esc(i.name)}</span><span class="q">${fmt(i.fields.qty)} ${esc(i.fields.unit||'')}</span></div>`).join('')).join('')}
/* ---------- selected cell ---------- */
async function showCell(){const s=await selected().catch(()=>null);if(!s)return;const key=Object.keys(ADDR).find(n=>normA(ADDR[n])===normA(s.sheet+'!'+s.addr));
 const el=$('#cell');if(key&&LINKS[key]){const L=LINKS[key];el.innerHTML=`<b>${esc(s.addr)} → ${esc(L.name)}</b><span class="mute">${esc(L.field)} — updates from TakeoffDesk</span><div class="acts"><button data-go="${esc(L.id)}">Show in TakeoffDesk</button><button data-un="${esc(key)}">Unlink</button></div>`}
 else el.innerHTML=`<b>${esc(s.addr)}</b><span class="mute">${s.value!==''&&s.value!=null?'“'+esc(String(s.value).slice(0,40))+'” — not linked':'Empty — click an item below to link it'}</span>`}
/* ---------- actions ---------- */
async function clickItem(id){const item=ITEMS.find(i=>i.id===id);const s=await selected();if(!item||!s)return;const f=$('#field').value;await linkCell(s,item,f);await saveLinks();await addresses();showCell();toast(s.addr+' linked to '+item.name)}
async function insertRow(){const s=await selected();if(!s)return;const item=pickItem();if(!item)return;
 const cols=['name','desc','qty','unit','rate'];for(let k=0;k<cols.length;k++){await linkCell({sheet:s.sheet,addr:colL(s.col+k)+(s.row+1)},item,cols[k])}
 await Excel.run(async ctx=>{const ws=ctx.workbook.worksheets.getItem(s.sheet);ws.getRange(colL(s.col+5)+(s.row+1)).formulas=[[`=${colL(s.col+2)}${s.row+1}*${colL(s.col+4)}${s.row+1}`]];await ctx.sync()});await saveLinks();await addresses();toast('BOQ row for '+item.name)}
let PICK=null;function pickItem(){if(PICK)return ITEMS.find(i=>i.id===PICK);toast('Click an item in the list first, then Insert BOQ row');return null}
async function insertAll(){const s=await selected();if(!s)return;if(!ITEMS.length)return toast('No items');const head=['Item','Description','Quantity','Unit','Rate','Amount'];
 await Excel.run(async ctx=>{const ws=ctx.workbook.worksheets.getItem(s.sheet);const hr=ws.getRange(colL(s.col)+(s.row+1)+':'+colL(s.col+5)+(s.row+1));hr.values=[head];hr.format.font.bold=true;await ctx.sync()});
 let r=s.row+2;let folder='';for(const it of ITEMS){if((it.folder||'General')!==folder){folder=it.folder||'General';await Excel.run(async ctx=>{const c=ctx.workbook.worksheets.getItem(s.sheet).getRange(colL(s.col)+r);c.values=[[folder]];c.format.font.bold=true;await ctx.sync()});r++}
  const cols=['name','desc','qty','unit','rate'];for(let k=0;k<cols.length;k++)await linkCell({sheet:s.sheet,addr:colL(s.col+k)+r},it,cols[k]);
  await Excel.run(async ctx=>{ctx.workbook.worksheets.getItem(s.sheet).getRange(colL(s.col+5)+r).formulas=[[`=${colL(s.col+2)}${r}*${colL(s.col+4)}${r}`]];await ctx.sync()});r++}
 await Excel.run(async ctx=>{const ws=ctx.workbook.worksheets.getItem(s.sheet);ws.getRange(colL(s.col+4)+r).values=[['Total']];ws.getRange(colL(s.col+4)+r).format.font.bold=true;ws.getRange(colL(s.col+5)+r).formulas=[[`=SUM(${colL(s.col+5)}${s.row+2}:${colL(s.col+5)}${r-1})`]];ws.getRange(colL(s.col+5)+r).format.font.bold=true;await ctx.sync()});
 await saveLinks();await addresses();toast(ITEMS.length+' items inserted and linked')}
async function newTakeoff(){const s=await selected();if(!s)return;const name=String(s.value||'').trim();if(!name)return toast('Type the item name in the selected cell first (for example “Floor tiles 600×600”)');
 const r=await call('xl_create',{name,type:$('#ntype').value});await loadItems();const item=ITEMS.find(i=>i.id===r.id);if(item)await linkCell({sheet:s.sheet,addr:colL(s.col+1)+(s.row+1)},item,'qty');await saveLinks();await addresses();toast('Draw “'+name+'” in TakeoffDesk — the quantity fills '+colL(s.col+1)+(s.row+1))}
/* ---------- start ---------- */
Office.onReady(async info=>{$('#ver').textContent='v'+(window.TKD_VERSION||'');loadLinks();await loadItems();try{await addresses()}catch(e){}showCell();
 Office.context.document.addHandlerAsync(Office.EventType.DocumentSelectionChanged,()=>showCell());
 $('#refresh').onclick=()=>refresh(false).catch(e=>toast(e.message));$('#q').oninput=renderList;
 $('#list').onclick=e=>{const d=e.target.closest('[data-id]');if(!d)return;PICK=d.dataset.id;document.querySelectorAll('.it').forEach(x=>x.style.borderColor=x===d?'var(--acc)':'');clickItem(d.dataset.id).catch(er=>toast(er.message))};
 $('#cell').onclick=async e=>{const g=e.target.closest('[data-go]'),u=e.target.closest('[data-un]');if(g){await call('xl_focus',{id:g.dataset.go}).catch(er=>toast(er.message));toast('Shown in TakeoffDesk')}if(u){const n=u.dataset.un;delete LINKS[n];await Excel.run(async ctx=>{const it=ctx.workbook.names.getItemOrNullObject(n);await ctx.sync();if(!it.isNullObject)it.delete();await ctx.sync()});await saveLinks();await addresses();showCell();toast('Unlinked — the value stays')}};
 $('#row').onclick=()=>insertRow().catch(e=>toast(e.message));$('#all').onclick=()=>insertAll().catch(e=>toast(e.message));$('#newto').onclick=()=>newTakeoff().catch(e=>toast(e.message));
 const tick=async()=>{try{await loadItems();if($('#auto').checked)await refresh(true)}catch(e){}};timer=setInterval(tick,4000)});
