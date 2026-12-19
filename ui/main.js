'use strict'
const $=id=>document.getElementById(id)
const e=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'","&#39;")
const api=(op,x={})=>window.__TAURI__.core.invoke("invoke_task",{op,x,language:locale})
const paths={sftp:'M3 4h18v12H3zM8 20h8M12 16v4M6 10h12M9 7l-3 3 3 3M15 7l3 3-3 3',home:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',jobs:'M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1',history:'M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2',logs:'M5 3h14v18H5zM9 8h6M9 12h6M9 16h4',help:'M3 5q4-3 9 0 5-3 9 0v15q-4-3-9 0-5-3-9 0zM12 5v15',plus:'M12 5v14M5 12h14',refresh:'M4 10a8 8 0 0 1 14-4l2 3M20 4v5h-5M20 14a8 8 0 0 1-14 4l-2-3M4 20v-5h5',win:'M2 7v-2a1 1 0 0 1 1-1h6l3 3h9v12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1zM2 10h19',wsl:'M3 4h18v16H3zM7 9l3 3-3 3M13 15h4',compose:'M12 2 2 7l10 5 10-5zM2 12l10 5 10-5M2 17l10 5 10-5',export:'M4 4h16v6H4zM4 14h16v6H4zM7 7h1M7 17h1',arrow:'M7 17 17 7M7 7h10v10',next:'M9 5l7 7-7 7',run:'M7 4v16l13-8z',clock:'M12 3a9 9 0 1 0 .001 0M12 7v5l4 2',close:'M6 6l12 12M18 6 6 18',drive:'M3 13l3-9h12l3 9M3 13h18v7H3zM7 16.5h1M11 16.5h1',checked:'M4 12l5 5L20 6'}
const icon=(name,size=18)=>`<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${paths[name]}"/></svg>`
const art=`<svg viewBox="0 0 90 84" class="driveArt" aria-hidden="true">
 <defs>
 <linearGradient id="top" x1=".07" y1=".23" x2=".86" y2=".9"><stop stop-color="#bec4cb"/><stop offset=".3" stop-color="#f5f6f8"/><stop offset=".7" stop-color="#d0d5dc"/><stop offset="1" stop-color="#a9b0b8"/></linearGradient>
 <linearGradient id="edge"><stop stop-color="#7c8490"/><stop offset=".13" stop-color="#bac2cd"/><stop offset=".8" stop-color="#9ca2ae"/><stop offset="1" stop-color="#636976"/></linearGradient>
 <linearGradient id="badge" x2=".25" y2="1"><stop stop-color="#50c4ff"/><stop offset="1" stop-color="#0766e9"/></linearGradient>
 </defs>
 <path d="M9 55 20 17Q21 12 27 12H63Q69 12 70 17L81 55V67Q81 73 74 73H16Q9 73 9 67Z" fill="url(#edge)" stroke="#777f8c"/>
 <path d="M10 55 21 17Q22 13 27 13H63Q68 13 69 17L80 55Q81 61 74 61H16Q9 61 10 55Z" fill="url(#top)" stroke="#ffffff" stroke-width=".9"/>
 <path d="M18 66.5H52" stroke="#686e79" stroke-width="2.5" stroke-linecap="round"/>
 <circle cx="72" cy="66.5" r="2.2" fill="#474f5b"/><circle cx="72" cy="66.5" r="1.3" fill="#82ffc9"/>
 <g transform="translate(45,37) scale(1,.85)"><circle r="17" fill="url(#badge)"/><path d="M-10 -5A11 11 0 1 1-9 7M-11 -11V-4H-4M0 -6V1L5 4" stroke="white" stroke-width="2.6" fill="none" stroke-linecap="round" stroke-linejoin="round"/></g>
</svg>`
paths.settings='M4 6h4m4 0h8M4 12h9m4 0h3M4 18h2m4 0h10M12 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M17 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0M10 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0'
paths.toggle='M3 5h18v14H3zM9 5v14'
paths.search='M18 18l4 4M19 10.5a8.5 8.5 0 1 1-17 0 8.5 8.5 0 1 1 17 0'
paths.home='M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z'
paths.wsl='M3 5h18v14H3zM7 9l3 3-3 3M13 15h4'
paths.compose='M12 3 2 8l10 5 10-5zM2 12l10 5 10-5M2 16l10 5 10-5'
let types, pages, words, plans
function translateShell(){
 types={win:tr('windowsFolder'),sftp:tr('sftp'),wsl:tr('wslFolder'),compose:tr('docker'),export:tr('exportTask')},pages={home:tr('overview'),jobs:tr('tasks'),history:tr('snapshots'),logs:tr('logs'),help:tr('help')}
 words={ok:tr('success'),error:tr('failure'),skip:tr('skipped')},plans={manual:tr('manual'),daily:tr('daily'),weekly:tr('weekly'),monthly:tr('monthly')}
 document.documentElement.lang=locale
 document.title=$('brand').textContent=tr('app')
 $('brandSub').textContent=locale==='en'?'':'BACKUP MANAGER'
 $('workspace').textContent=tr('workspace')
 $('settingsButton').innerHTML=icon('settings')+tr('settings')
 $('toggle').innerHTML=icon('toggle',20)
 $('toggle').title=tr('toggleSidebar')
 $('toggle').setAttribute('aria-label',tr('toggleSidebar'))
 window.__TAURI__.core.invoke('set_language',{language:locale}).catch(console.warn)
}
function applyPreferences(prefs){
 if(prefs)Object.assign(S,prefs)
 const main=document.querySelector('main')
 const scroll=main.scrollTop, sidebarScroll=$('sidebar').scrollTop
 const expanded=[...main.querySelectorAll('.taskInfo')].map(el=>el.open)
 const query=$('query'), selection=query&&[query.selectionStart,query.selectionEnd]
 const focused=document.activeElement, focusId=focused?.id
 const controls='#sidebar button,main button,main summary'
 const index=[...document.querySelectorAll(controls)].indexOf(focused)
 translateShell()
 if(!S.platform)return
 render()
 main.querySelectorAll('.taskInfo').forEach((el,i)=>el.open=Boolean(expanded[i]))
 if(selection&&$('query'))$('query').setSelectionRange(...selection)
 if(!focused?.isConnected){
   const replacement=$(focusId)||document.querySelectorAll(controls)[index]
   replacement?.focus({preventScroll:true})
 }
 main.scrollTop=scroll
 $('sidebar').scrollTop=sidebarScroll
}
window.refreshPreferences=async()=>{
 try{
   const prefs=await api('preferences')
   preference=preferredLanguage()
   locale=resolveLanguage(preference)
   applyPreferences(prefs)
 }catch(ex){toast(tr('preferencesError')+' '+ex,true)}
}
const btn=(a,s,cls='',id='',i='')=>`<button data-do="${a}" data-id="${e(id)}" class="${cls}" ${a==='close'||a==='pick'?'aria-label="'+tr(a==='pick'?'browse':'close')+'"':''}>${i?icon(i,16):''}${s}</button>`
paths.incoming=paths.sftp
const ico=k=>`<span class="ico ${k}">${icon(k,20)}</span>`
const tag=(s,c='')=>`<span class="tag ${c}">${e(s)}</span>`
const empty=(i,title,desc,extra='')=>`<div class="panel empty">${ico(i)}<h3>${title}</h3><p>${desc}</p>${extra}</div>`
const line=(s,extra='')=>`<div class="card-title"><h2>${s}</h2>${extra}</div>`
const options=(obj,v)=>Object.entries(obj).map(([k,t])=>`<option value="${e(k)}" ${k===v?'selected':''}>${e(t)}</option>`).join('')
const size=n=>{let i=0;while(n>=1024&&i<4){n/=1024;i++}return n.toFixed(i>2?2:i?1:0)+' '+['B','KiB','MiB','GiB','TiB'][i]}
const windows=()=>S.platform==='Windows'
const homePath=(...p)=>[S.home,...p].join(S.separator)
const isLin=j=>windows()&&['wsl','compose'].includes(j.kind)
const join=j=>j.kind==='incoming'?tr('incomingRepo'):j.kind==='sftp'?j.user+'@'+j.host+':'+j.port+'  '+j.src:j.kind==='win'||(!windows()&&j.kind==='compose')?j.src:j.distro+(j.kind==='export'?tr('fullSystem'):'  ·  '+j.src)
const plan=j=>j.kind==='incoming'?tr('restoreOnly'):j.enabled?(plans[j.period]+(j.period==='manual'?'':' '+j.time)):tr('disabled')
const input=(id,value='',ph='',type='text',attr='')=>`<input id="${id}" value="${e(value)}" placeholder="${e(ph)}" type="${type}" ${attr}>`
const picker=(id,v,ph,disabled=false)=>`<div class="picker">${input(id,v,ph,'text',disabled?'disabled':'')}${disabled?'':btn('pick',icon('win'),'',id)}</div>`
let S={tasks:[],logs:[],distros:[],running:[],keys:[]},page='home',active='',timer,form={},busy=false,waiting=false,token=0,pendingRestore=null,filter=''
const job=id=>S.tasks.find(t=>t.id===id),keyed=j=>S.keys.includes(j.id)
const last=j=>S.logs.find(l=>l.id===j.id&&l.action===messages.backUp[1])
function toast(s,bad=false){clearTimeout(timer);let t=$('toast');t.className=bad?'bad':'';t.textContent=String(s);t.hidden=false;timer=setTimeout(()=>t.hidden=true,bad?9500:4600)}
window.warnClose=()=>toast(tr('waitClose'))
let opener
function close(){
 if(busy||$('overlay').hidden)return
 pendingRestore=null
 $('overlay').hidden=true
 $('overlay').replaceChildren()
 document.querySelector('aside').inert=document.querySelector('main').inert=false
 const prior=opener
 opener=null
 if(prior?.isConnected)prior.focus()
 else $('nav').querySelector('.active')?.focus()
}
function dialog(title,html,foot=''){
 const o=$('overlay')
 o.hidden=false
 document.querySelector('aside').inert=document.querySelector('main').inert=true
 o.innerHTML=`<section class="modal" tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="dialogTitle"><div class="row"><h2 id="dialogTitle">${title}</h2>${busy?'':btn('close',icon('close'),'ghost')}</div>${html}${foot?'<footer>'+foot+'</footer>':''}</section>`
 for(const label of o.querySelectorAll('label')){
   const control=label.nextElementSibling
   const field=control?.matches('input,select,textarea')?control:control?.querySelector('input,select,textarea')
   if(field?.id&&!label.querySelector('input'))label.htmlFor=field.id
 }
 o.querySelector('#excludes')?.setAttribute('aria-label',tr('excludes'))
 o.querySelector('[role=dialog]').focus({preventScroll:true})
}
function wait(s,msg=tr('wait')){busy=true;dialog(s,`<div class="spinner"></div><p>${msg}</p>`)}
let snapshotPage=1,snapshotRevision=null,snapshotData=null,snapshotQueue=Promise.resolve()
async function refresh(p=page){
 S=await api("state")
 snapshotData=null
 page=p
 render()
}
function render(){
 $('settingsButton').hidden=S.platform==='macOS'
 if(page!=='history'){snapshotData=null;snapshotRevision=null;snapshotPage=1}
 types.win=windows()?tr('windowsFolder'):tr('localFolder')
 repoBase=[S.base,'Repositories',''].join(S.separator)
 plainBase=[S.base,'Plain',''].join(S.separator)
 token++
 $('title').textContent=pages[page]
 $('nav').innerHTML=Object.keys(pages).slice(0,4).map(k=>btn('nav',icon(k)+pages[k]+(k==='jobs'?`<i>${S.tasks.length}</i>`:''),k===page?'active':'',k)).join('')
 $('helpBtn').innerHTML=icon('help')+tr('help');$('helpBtn').className=page==='help'?'active':''
 document.querySelector('aside button.active')?.setAttribute('aria-current','page')
 if(page!=='help')$('helpBtn').removeAttribute('aria-current')
 $('status').innerHTML=`<strong>${tr('sysStatus')}</strong><div><i class="dot ${S.engine?'good':''}"></i>${S.engine?tr('ready'):tr('missing')}</div><div><i class="dot ${S.running.length?'good':''}"></i>${windows()?('WSL '+(S.running.length?tr('running'):tr('stopped'))):e(S.platform)+tr('native')}</div>`
 $('actions').innerHTML=btn('refresh',icon('refresh',17),'toolbarIcon')+(page==='history'?btn('external',tr('openExternal'))+btn('import',tr('reconnect'),'primary','','plus'):page==='logs'||page==='help'?'':btn('new',tr('newTask'),'primary','win','plus'))
 const reload=$('actions').querySelector('[data-do=refresh]')
 reload.title=tr('refresh')
 reload.setAttribute('aria-label',tr('refresh'))
 $('view').dataset.page=page
 if(page==='jobs'||page==='logs'){
   const hint=tr(page==='jobs'?'findTask':'findLogs')
   $('actions').insertAdjacentHTML('afterbegin',`<label class="search">${icon('search',15)}<input type="search" id="query" aria-label="${hint}" placeholder="${hint}" value="${e(queries[page])}"></label>`)
 }
 $('view').innerHTML=({home:home,jobs:tasks,logs:logview,history:historyView,help:help})[page]()
 if($('query')){
   $('view').insertAdjacentHTML('beforeend',`<div id="noMatch" hidden role="status">${empty('search',tr('noMatch'),tr('changeSearch'))}</div>`)
   applySearch()
 }
 $('current')?.setAttribute('aria-label',tr('tasks'))
 $('filter')?.setAttribute('aria-label',tr('allResults'))
}
function home(){
 let d=S.disk,free=d?size(d.free):tr('offline'),used=d?Math.max(.4,100*(1-d.free/d.total)):0
 let recent=S.tasks.slice().sort((a,b)=>(last(b)?.at||'').localeCompare(last(a)?.at||'')).slice(0,5)
 const percent=Math.round(used)
 return `<section class="hero">
  <div class="disk">${art}<div class="driveDetails">
  <div class="baseRow"><h2>${tr('storageTitle')}</h2></div>
  ${btn('folder','<span dir="auto">'+e(S.base)+'</span>'+icon('arrow',14),'pathLink','entry')}
  ${d?`<div class="progress" aria-hidden="true"><div style="width:${used}%"></div></div>
  <div class="capacity"><span>${tr('space',{free,total:size(d.total)})}</span><span>${tr('used',{percent})}</span></div>`:`<p class="offline">${free}</p>`}
  </div></div>
 <div class="summary">${[['jobs',tr('tasks'),S.tasks.length],['clock',tr('scheduled'),S.tasks.filter(j=>j.enabled&&j.period!=='manual').length],['checked',tr('lastSuccess'),S.logError?'—':S.tasks.filter(j=>last(j)?.status==='ok').length]].map(([i,l,v])=>`<div class="stat">${icon(i,17)}<span>${l}</span><b>${v}</b></div>`).join('')}</div></section>
 ${line(tr('quick'),windows()?btn('new',tr('exportWSL')+icon('next',14),'text','export'):btn('nav',tr('guide')+icon('next',14),'text','help'))}
 <div class="quick ${windows()?'':'unix'}">${[['win',tr('localHint')],['sftp',tr('sftpHint')],['wsl',tr('wslHint')],['compose',tr('dockerHint')]].filter(([k])=>windows()||k!=='wsl').map(([k,s])=>btn('new',`${ico(k)}<b>${types[k]}</b><small>${s}</small>${icon('next',15)}`,'',k)).join('')}</div>
 ${line(tr('recent'),btn('nav',tr('allTasks')+icon('next',14),'text','jobs'))}
 ${!recent.length?empty('history',tr('noTasks'),tr('noTasksHint')):`<div class="panel">${recent.map(j=>`<div class="item">${ico(j.kind)}<div class="name"><b>${e(j.name)}</b><span class="path">${e(join(j))}</span></div><small>${e(last(j)?.at||plan(j))}</small>${last(j)?tag(words[last(j).status],last(j).status):tag(tr(S.logError?'logUnavailable':'never'))}${j.kind==='incoming'?btn('see',tr('view'),'',j.id):btn('run',tr('backUp'),'',j.id,'run')}</div>`).join('')}</div>`}`
}
const queries={jobs:'',logs:''}
function applySearch(){
 const needle=queries[page].trim().toLocaleLowerCase()
 const rows=document.querySelectorAll('#view .task,#view .log')
 let visible=0
 for(const row of rows){
   row.hidden=!row.textContent.toLocaleLowerCase().includes(needle)
   if(!row.hidden)visible++
 }
 $('noMatch').hidden=!rows.length||visible>0
}
function tasks(){
 return S.tasks.length?'<div class="panel taskList">'+S.tasks.map(j=>`<div class="task"><div class="row">${ico(j.kind)}<div class="name"><b>${e(j.name)}</b><small>${types[j.kind]||tr('external')}　${j.plain?tr('plain'):tr('encrypted')}　${e(plan(j))}　${j.keep?tr('keep',{count:j.keep}):tr('keepAll')}</small></div>${last(j)?tag(words[last(j).status],last(j).status):tag(tr(S.logError?'logUnavailable':'never'))}</div>
 <details class="taskInfo"><summary>${tr('showMore')}</summary><div class="details"><p><span>${tr('source')}</span>${e(join(j))}</p><p><span>${tr('repository')}</span>${e(j.repo)}</p></div></details>
 <div class="row"><div class="flex">${j.kind==='incoming'?btn('remove',tr('remove'),'',j.id):btn('edit',tr('edit'),'',j.id)}${btn('folder',j.plain?tr('folder'):tr('repository'),'',j.id)}${keyed(j)?btn('keycopy',tr('recoveryKey'),'',j.id):''}</div><div class="flex">${btn('see',tr('snapshots'),'text',j.id)}${j.kind==='incoming'?'':btn('run',tr('backupNow'),'primary',j.id,'run')}</div></div></div>`).join('')+'</div>':empty('jobs',tr('firstTask'),tr('firstTaskHint'),btn('new',tr('newTask'),'primary','win','plus'))
}
function snapshotRows(j,{rows,page,pages,total,changed}){
 if(changed)return '<div role="status">'+empty('history',tr('historyChanged'),tr('historyChangedHint'),btn('restartHistory',tr('historyReload')))+'</div>'
 if(!rows.length)return empty('history',tr('noSnapshots'),tr('noSnapshotsHint'))
 const range=tr('snapshotRange',{page,pages,total})
 const pager=(n,label,content)=>`<button data-do="snapPage" data-id="${n}" aria-label="${tr(label)}" title="${tr(label)}" ${n===page?'disabled':''}>${content||tr(label)}</button>`
 const controls=pages>1?`<div class="paging">
   <span role="status">${range}</span>
   <div class="flex">
    ${pager(1,'firstPage',icon('first',15))}
    ${pager(Math.max(1,page-1),'previousPage')}
    ${pager(Math.min(pages,page+1),'nextPage')}
    ${pager(pages,'lastPage',icon('last',15))}
   </div></div>`:''
 const dates=new Intl.DateTimeFormat(locale,{dateStyle:'medium',timeStyle:'medium',hour12:false})
 const list=rows.map(s=>{
   const short=s.short_id||s.id.slice(0,8)
   const action=tr(j.plain?'openFolder':'restoreTo')
   const date=new Date(s.time)
   const label=Number.isFinite(date.valueOf())?dates.format(date):s.time
   return `<div class="item">${ico('history')}<div class="name"><b>${e(label)}</b><small>${e(short)}　${fileCount(s.summary?.total_files_processed)}</small></div>
   <small>${s.summary?.total_bytes_processed==null?'—':size(s.summary.total_bytes_processed)}</small>
   <button data-do="${j.plain?'browse':'restore'}" data-id="${e(s.id)}" aria-label="${e(tr('snapshotAction',{action,snapshot:short}))}">${action}</button></div>`
 }).join('')
 return controls+`<div class="panel">${list}</div>`+controls
}
paths.first='M5 5v14M18 5l-7 7 7 7'
paths.last='M19 5v14M6 5l7 7-7 7'
// Always bind actions to a row in the currently displayed task and page.
function snapshotChoice(snapshot,plain){
 const task=job(active)
 const row=snapshotData?.rows?.find(item=>item.id===snapshot)
 if(!row||!task||task.plain!==plain||snapshotData.id!==active||snapshotData.page!==snapshotPage)
   throw tr('snapshotSelectionExpired')
 return {id:active,snapshot,time:row.time,revision:snapshotData.revision}
}
function restoreRequest(choice,target){
 if(!choice||choice.id!==active||choice.revision!==snapshotData?.revision)
   throw tr('snapshotSelectionExpired')
 const {id,snapshot}=snapshotChoice(choice.snapshot,false)
 return {id,snapshot,target}
}
function restartHistory(){
 snapshotRevision=null
 snapshotData=null
 snapshotPage=1
 render()
}
function historyView(){
 if(!S.tasks.length){
   snapshotData=null;snapshotRevision=null;snapshotPage=1
   return empty('history',tr('noHistory'),tr('noHistoryHint'),btn('import',tr('reconnect')))
 }
 if(!job(active)){active=S.tasks[0].id;snapshotPage=1;snapshotData=null;snapshotRevision=null}
 const j=job(active),seq=token
 // Keep just the visible page when relabeling it. Serial requests avoid
 // contending for the job lock if the selection changes while loading.
 const cached=snapshotData?.id===active&&snapshotData.page===snapshotPage
 if(!cached){
   snapshotData=null
   snapshotQueue=snapshotQueue.then(async()=>{
     if(seq!==token)return
     try{
       const result=await api('snapshots',{id:j.id,page:snapshotPage})
       if(seq!==token)return
       // Do not combine pages when another backup, deletion or reordering changed the list.
       if(snapshotRevision?.id===j.id&&snapshotRevision.value!==result.revision){
         snapshotData={id:j.id,page:snapshotPage,changed:true}
         $('snaps').innerHTML=snapshotRows(j,snapshotData)
         return
       }
       snapshotRevision={id:j.id,value:result.revision}
       snapshotPage=result.page
       snapshotData={...result,id:j.id}
       $('snaps').innerHTML=snapshotRows(j,result)
     }catch(ex){
       if(seq===token)$('snaps').innerHTML=empty('history',tr('snapshotError'),e(ex),btn('refresh',tr('retry')))
     }
   })
 }
 return `<div class="toolbar"><select id="current">${options(Object.fromEntries(S.tasks.map(t=>[t.id,t.name])),active)}</select>${btn('check',j.plain?tr('verifyFiles'):tr('verifyRepo'),'',active)}${btn('folder',j.plain?tr('browseFolder'):tr('browseRepo'),'',active)}</div>
 <div class="hint">${e(j.repo)}<br>${j.plain?tr('copyRecovery'):tr('newFolder')}${j.kind==='export'?tr('exportRecovery'):''}</div>
 <div class="card-title"><h2 id="snapHeading" tabindex="-1">${tr('versions')}</h2></div>
 <div id="snaps">${cached?snapshotRows(j,snapshotData):`<div class="loading" role="status"><div class="spinner"></div>${tr('loading')}</div>`}</div>`
}
function logview(){
 if(S.logError)return empty('logs',tr('logsError'),e(S.logError),btn('refresh',tr('retry')))
 const logs=S.logs.filter(l=>!filter||l.status===filter)
 return `<div class="toolbar"><select id="filter">${options({'':tr('allResults'),...words},filter)}</select>${tag(tr('latest'))}</div>`+(logs.length?`<div class="panel">${logs.map(l=>`<div class="log"><div class="row"><b>${e(l.name)}　·　${e(locale==='en'?l.actionEn:l.action)}</b><div class="flex"><small>${e(l.at)}</small>${tag(words[l.status],l.status)}</div></div><p>${e(locale==='en'?l.detailEn:l.detail)}</p></div>`).join('')}</div>`:empty('logs',tr('noLogs'),tr('noLogsHint')))
}
function help(){
 return `${lanHelp()}<div class="panel doc"><h3>${tr('helpSource')}</h3><p>${tr('helpRepo',{path:e(repoBase+tr('nameHint'))})}</p><p>${tr('helpSchedule')}${windows()?tr('wslSchedule'):S.platform==='macOS'?tr('macSchedule'):tr('linuxSchedule')}</p>${btn('folder',tr('openDefault'),'','entry','win')}${btn('folder',tr('settingsLogs'),'','data')}</div>
 <div class="panel doc"><h3>${tr('helpKeys')}</h3><p>${tr('helpOffline')}</p><p>${tr('helpSync',{path:e(S.keydir)})}</p>${btn('folder',tr('showKeys'),'','keys','win')}</div>
 <div class="panel doc"><h3>${tr('helpVerify')}</h3><p>${tr('helpSteps')}${windows()?tr('winRestore'):tr('unixRestore')}${tr('helpPlain')}</p><p>${tr('helpReconnect')}</p>${btn('import',tr('reconnect'))}</div>
 <div class="hint warn">${tr('helpLimits')}</div>`
}
let repoBase=''
function incomingDialog(){
 dialog(tr('openExternal'),`<p>${tr('externalHint')}</p>
 <label>${tr('displayName')}</label>${input('externalName','',tr('exampleMac'))}
 <label>${tr('received')}<small>${tr('configHint')}</small></label>${picker('externalRepo','',repoBase+'MacDocs')}
 <label>${tr('passwordPath')}</label>${picker('externalKey','',S.desktop+S.separator+'MacDocs.txt')}
 <div class="hint">${tr('externalWarning')}</div>`,cancel()+btn('incoming',tr('verifyOpen'),'primary'))
}
let plainBase=''
const defaultBase=()=>val('storage')==='plain'?plainBase:repoBase
function networkFields(f,frozen){
 return `<div class="fields"><div><label>${tr('host')}</label>${input('host',f.host,'192.168.1.20','text',frozen?'disabled':'')}</div><div><label>${tr('port')}</label>${input('port',f.port||22,'','number',frozen?'disabled':'min="1" max="65535"')}</div><div><label>${tr('user')}</label>${input('user',f.user,tr('username'),'text',frozen?'disabled':'')}</div></div>
 <label>${tr('remoteFolder')}<small>${tr('remoteExample')}</small></label>${input('src',f.src,'/Users/me/Documents','text',frozen?'disabled':'')}
 <label>${tr('identity')}<small>${tr('keyWarning')}</small></label>${picker('identity',f.identity,homePath('.ssh','backup_ed25519'))}
 <label>${tr('fingerprint')}<small>${tr('pinWarning')}</small></label><div class="picker">${input('fingerprint',f.fingerprint,'SHA256:…')}${btn('probe',tr('testConnection'),'test')}</div><p id="probeResult"></p>`
}
function storageField(f,mode,off,frozen){
 return `${mode?`<label>${tr('storage')}</label><select id="storage" ${off}>${options({encrypted:tr('encryptedMode'),plain:tr('plainMode')},f.plain?'plain':'encrypted')}</select>`:''}
 <label>${tr('destination')}<small>${mode?tr('storageHint'):tr('emptyFolder')}</small></label>${picker('repo',f.repo,(f.plain?plainBase:repoBase)+tr('nameHint'),frozen)}
 <div class="hint warn" id="plainNote" ${f.plain?'':'hidden'}>${tr('plainWarning')}</div>`
}
function lanHelp(){return `<div class="panel doc"><h3>${tr('networkTitle')}</h3><p>${tr('networkHelp')}</p><p>${tr('nasHelp')}</p>${btn('new',tr('newSftp'),'primary','sftp','sftp')}${btn('external',tr('openExternal'))}${btn('folder',tr('senderGuide'),'','program')}</div>`}
const cancel=()=>btn('close',tr('cancel'))
const val=id=>$(id)?.value.trim()||''
function edit(k,j){
 const frozen=j&&(keyed(j)||j.plain)
 form=j?{...j}:{id:'',kind:k,name:'',src:'',distro:S.distros.includes('Ubuntu')?'Ubuntu':S.distros[0]||'Ubuntu',repo:'',period:'manual',time:'20:00',keep:0,enabled:true,excludes:''}
 const f=form,off=frozen?'disabled':'',full=k==='export',net=k==='sftp',mode=net||k==='win'
 dialog(j?tr('editTask'):tr('createTask'),`${j?`<p>${types[k]}</p>`:`<div class="types ${windows()?'':'unix'}">${Object.keys(types).filter(t=>windows()||!["wsl","export"].includes(t)).map(t=>btn('new',types[t],k===t?'chosen':'',t,t)).join('')}</div>`}
 <div class="fields"><div><label>${tr('taskName')}</label>${input('name',f.name,tr('exampleProjects'),'text','maxlength="60"')}</div>${mode||!windows()?'':`<div><label>${tr('distribution')}</label><select id="distro" ${off}>${options(Object.fromEntries([...S.distros,f.distro].map(d=>[d,d])),f.distro)}</select></div>`}</div>
 ${full?'':net?networkFields(f,frozen):`<label>${k==='compose'?tr('projectFolder'):k==='win'?tr('localSource'):tr('linuxSource')}</label>${k==='win'||!windows()?picker('src',f.src,homePath('Projects'),frozen):input('src',f.src,k==='compose'?tr('exampleService'):'/root/workspace','text',off)}`}
 ${storageField(f,mode,off,frozen)}
 <div class="fields"><div><label>${tr('frequency')}</label><select id="period" ${full?'disabled':''}>${options(plans,f.period)}</select></div><div><label>${tr('time')}</label>${input('time',f.time,'','time',f.period==='manual'?'disabled':'')}</div><div><label>${tr('retention')}<small>${tr('forever')}</small></label>${input('keep',f.keep,'','number',f.plain?'disabled':'min="0" max="10000"')}</div></div>
 <label class="flex" id="enableRow" ${f.period==='manual'?'hidden':''}><input id="enabled" type="checkbox" ${f.enabled?'checked':''}>${tr('enable')}</label>
 ${full?'':`<details class="more" ${f.excludes?'open':''}><summary>${tr('excludes')}</summary><div class="row"><label>${tr('onePerLine')}</label>${btn('template',tr('addRules'),'text')}</div><textarea rows="3" id="excludes" placeholder="node_modules">${e(f.excludes)}</textarea></details>`}
 <div class="hint ${['compose','export'].includes(k)?'warn':''}">${({sftp:tr('sshNotice'),win:tr('folderNotice'),wsl:tr('wslNotice'),compose:tr('composeNotice'),export:tr('exportNotice')})[k]}${tr('keyNotice')}</div>
 <div class="hint warn" id="prune" ${f.keep?'':'hidden'}>${tr('pruneWarning')}</div>`,
 (j?btn('remove',tr('removeTask'),'danger',j.id):'')+cancel()+btn('save',tr('saveTask'),'primary'))
 $('repo').dataset.auto=j?'no':'yes'
 $('name').focus()
}
document.addEventListener('input',ev=>{
 const id=ev.target.id
 if(id==='query'){queries[page]=ev.target.value;applySearch();return}
 if(id==='name'&&$('repo').dataset.auto==='yes')$('repo').value=defaultBase()+val('name').replace(/[\\/:*?"<>|]/g,'_')
 if(id==='repo')$('repo').dataset.auto=val('repo')?'no':'yes'
 if(id==='keep')$('prune').hidden=!Number(val('keep'))
})
document.addEventListener('change',ev=>{
 switch(ev.target.id){
 case 'storage':{
 const plain=val('storage')==='plain'
 $('plainNote').hidden=!plain
 $('keep').disabled=plain
 if(plain){$('keep').value=0;$('prune').hidden=true}
 $('repo').placeholder=defaultBase()+tr('nameHint')
 if($('repo').dataset.auto==='yes')$('name').dispatchEvent(new Event('input',{bubbles:true}))
 break}
 case 'current':active=val('current');restartHistory();$('current').focus();break
 case 'filter':filter=val('filter');render();break
 case 'period':$('time').disabled=$('enableRow').hidden=val('period')==='manual';break
 }
})
function readForm(){
 return {...form,plain:val('storage')==='plain',...(form.kind==='sftp'?{host:val('host'),port:Number(val('port')),user:val('user'),identity:val('identity'),fingerprint:val('fingerprint')}:{}),name:val('name'),src:val('src'),distro:val('distro')||form.distro,repo:val('repo')||defaultBase()+val('name'),period:val('period'),time:val('time')||'20:00',enabled:val('period')==='manual'||$('enabled').checked,keep:Number(val('keep')),excludes:val('excludes')}
}
async function perform(op,x,title){
 wait(title)
 try{
 const r=await api(op,x)
 busy=false;close()
 if(op==='reconnect'){active=r;snapshotPage=1}
 await refresh(op==='remove'?'jobs':op==='reconnect'?'history':page)
 if(op==='restore'||op==='check')dialog(tr('completed'),`<p>${e(r)}</p>`,btn('close',tr('done'),'primary'))
 else toast(op==='remove'?tr('removed'):op==='reconnect'?tr('reconnected'):r)
 }catch(ex){
 busy=false;close();await refresh()
 dialog(tr('failed'),`<p>${e(ex)}</p>`,btn('close',tr('dismiss')))
 }
}
document.addEventListener('keydown',ev=>{
 if($('settingsDialog')?.open)return
 if($('overlay').hidden){
   if((ev.ctrlKey||ev.metaKey)&&ev.key.toLowerCase()==='f'&&$('query')){
     ev.preventDefault()
     $('query').focus()
     $('query').select()
   }
   return
 }
 if(ev.key==='Escape'&&!waiting)close()
 if(ev.key!=='Tab')return
 const items=[...$('overlay').querySelectorAll('button:enabled,input:enabled,textarea:enabled,select:enabled,summary')].filter(x=>x.getClientRects().length)
 if(!items.length){ev.preventDefault();return}
 const index=items.indexOf(document.activeElement)
 if(index<0||(ev.shiftKey?index===0:index===items.length-1)){
   ev.preventDefault()
   items[ev.shiftKey?items.length-1:0].focus()
 }
})
document.addEventListener('click',async ev=>{
 const b=ev.target.closest('[data-do]')
 if(!b||busy||waiting||(!$('overlay').hidden&&!b.closest('#overlay')))return
 const a=b.dataset.do,id=b.dataset.id,j=job(id)
 if($('overlay').hidden)opener=b
 waiting=true;b.disabled=true
 try{
 switch(a){
 case 'toggle':{
   const hidden=$('sidebar').hidden=!$('sidebar').hidden
   $('toggle').setAttribute('aria-expanded',String(!hidden))
   break}
 case 'nav':case 'help':page=id||'help';render();document.querySelector('main').scrollTop=0;document.querySelector('aside button.active')?.focus();break
 case 'refresh':await refresh();break
 case 'new':edit(id);break
 case 'edit':edit(j.kind,j);break
 case 'close':close();break
 case 'folder':await api('open',{id});break
 case 'pick':{
 const s=await api('pick',{file:id==='externalKey'||id==='identity'})
 if(s){$(id).value=s;$(id).dispatchEvent(new Event('input',{bubbles:true}))}
 break}
 case 'template':$('excludes').value=Array.from(new Set([...val('excludes').split('\n'),'node_modules','.venv','__pycache__','target'].filter(Boolean))).join('\n');break
 case 'probe':{
 $('probeResult').textContent=tr('probing')
 try{$('probeResult').textContent=await api('probe',readForm())}catch(ex){$('probeResult').textContent=String(ex)}
 break}
 case 'browse':{
 const choice=snapshotChoice(id,true)
 await api('showplain',{id:choice.id,snapshot:choice.snapshot});break}
 case 'save':{
 const data=readForm()
 if(!data.name)throw tr('missingName')
 if(!data.src&&data.kind!=='export')throw tr('missingSource')
 if(!Number.isInteger(data.keep)||data.keep<0||data.keep===1||data.keep>10000)throw tr('invalidKeep')
 if(data.keep&&!$('prune').querySelector('input')){
 $('prune').insertAdjacentHTML('beforeend',`<label class="flex"><input type="checkbox" id="confirmPrune">${tr('pruneConfirm')}</label>`)
 }
 if(data.keep&&!$('confirmPrune').checked){$('prune').scrollIntoView();throw tr('confirmRetention')}
 await api('save',data);close();await refresh('jobs');toast(tr('saved'));break}
 case 'remove':dialog(tr('removeTask'),`<p>${tr('removePrompt',{name:e(j.name)})}</p>`,cancel()+btn('delete',tr('confirmRemove'),'danger',id));break
 case 'delete':await perform('remove',{id},tr('removing'));break
 case 'keycopy':await perform('keycopy',{id},tr('checkingKey'));break
 case 'see':active=id;page='history';restartHistory();$('current').focus();break
 case 'restartHistory':restartHistory();$('snapHeading').focus();break
 case 'snapPage':snapshotPage=Number(id);render();document.querySelector('main').scrollTop=0;$('snapHeading').focus({preventScroll:true});break
 case 'run':dialog(tr('backupNow'),`<p><b>${e(j.name)}</b><br>${e(join(j))}<br>→ ${e(j.repo)}</p>${j.plain?`<div class="hint warn">${tr('plainConfirm')}</div>`:!keyed(j)?`<div class="hint">${tr('keyConfirm')}</div>`:''}${j.kind==='compose'?`<div class="hint warn">${tr('dockerConfirm')}</div>`:''}${j.kind==='export'?`<div class="hint warn">${tr('exportConfirm')}</div>`:''}${j.keep?`<div class="hint warn">${tr('prunePrompt',{count:j.keep})}</div>`:''}`,cancel()+btn('backup',tr('startBackup'),'primary',id));break
 case 'backup':await perform(a,{id},j.plain?tr('copying'):tr('encrypting'));break
 case 'check':await perform(a,{id},tr('verifying'));break
 case 'restore':{
 pendingRestore=snapshotChoice(id,false)
 const selected=job(pendingRestore.id)
 dialog(tr('restoreSnapshot'),`<p>${e(selected.name)}　·　${e(pendingRestore.time)}<br>${e(pendingRestore.snapshot)}</p><label>${tr('restoreFolder',{os:isLin(selected)?'Linux':e(S.platform)})}</label>${isLin(selected)?input('target','','/root/restored'):picker('target','',homePath('Restored'))}<div class="hint warn">${tr('restoreWarning')}</div>`,cancel()+btn('recover',tr('startRestore'),'primary'));break}
 case 'recover':if(!val('target'))throw tr('missingTarget')
 await perform('restore',restoreRequest(pendingRestore,val('target')),tr('restoring'));break
 case 'external':incomingDialog();break
 case 'incoming':{
 const r=await api('incoming',{name:val('externalName'),repo:val('externalRepo'),identity:val('externalKey')});active=r;snapshotPage=1;close();await refresh('history');toast(tr('opened'));break}
 case 'import':dialog(tr('reconnect'),`<label>${tr('kitFolder')}</label>${picker('keyfolder','',tr('kitHint'))}<label>${tr('currentRepo')}</label>${picker('move','',tr('movedHint'))}${windows()?`<label>${tr('distroName')}</label>`+input('distribution','',tr('renamedHint')):''}<div class="hint">${tr('importHint')}</div>`,cancel()+btn('connect',tr('connect'),'primary'));break
 case 'connect':{
 const r=await api('reconnect',{folder:val('keyfolder'),repo:val('move'),distro:val('distribution')});active=r;snapshotPage=1;close();await refresh('history');toast(tr('reconnected'));break}
 }
 }catch(ex){toast(ex,true)}finally{
   waiting=false;b.disabled=false
   if($('overlay').hidden&&document.activeElement===document.body){
     if(b.isConnected)b.focus()
     else document.querySelector('aside button.active')?.focus()
   }
 }
})
function loadFailure(ex){$('settingsButton').hidden=/Mac/.test(navigator.platform);$('view').textContent=tr('loadError')+ex;toast(ex,true)}
translateShell()
$('title').textContent=tr('overview')
$('view').textContent=tr('loading')
refresh().catch(loadFailure)
