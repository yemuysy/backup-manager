'use strict'
const $=id=>document.getElementById(id)
const e=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'","&#39;")
const api=(op,x={})=>window.__TAURI__.core.invoke("invoke_task",{op,x})
const paths={sftp:'M3 4h18v12H3zM8 20h8M12 16v4M6 10h12M9 7l-3 3 3 3M15 7l3 3-3 3',home:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',jobs:'M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1',history:'M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2',logs:'M5 3h14v18H5zM9 8h6M9 12h6M9 16h4',help:'M3 5q4-3 9 0 5-3 9 0v15q-4-3-9 0-5-3-9 0zM12 5v15',plus:'M12 5v14M5 12h14',refresh:'M4 10a8 8 0 0 1 14-4l2 3M20 4v5h-5M20 14a8 8 0 0 1-14 4l-2-3M4 20v-5h5',win:'M2 7v-2a1 1 0 0 1 1-1h6l3 3h9v12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1zM2 10h19',wsl:'M3 4h18v16H3zM7 9l3 3-3 3M13 15h4',compose:'M12 2 2 7l10 5 10-5zM2 12l10 5 10-5M2 17l10 5 10-5',export:'M4 4h16v6H4zM4 14h16v6H4zM7 7h1M7 17h1',arrow:'M7 17 17 7M7 7h10v10',next:'M9 5l7 7-7 7',run:'M7 4v16l13-8z',clock:'M12 3a9 9 0 1 0 .001 0M12 7v5l4 2',close:'M6 6l12 12M18 6 6 18',drive:'M3 13l3-9h12l3 9M3 13h18v7H3zM7 16.5h1M11 16.5h1',checked:'M4 12l5 5L20 6'}
const icon=(name,size=18)=>`<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${paths[name]}"/></svg>`
const art=`<svg class="art" viewBox="0 0 425 194" preserveAspectRatio="xMaxYMid slice" aria-hidden="true">
<defs><linearGradient id="line"><stop stop-color="#b4ebcc" stop-opacity="0"/><stop offset="1" stop-color="#b4ebcc" stop-opacity=".36"/></linearGradient><linearGradient id="top" x2="0.7" y2="1"><stop stop-color="#b5f1d7"/><stop offset="1" stop-color="#69bba1"/></linearGradient><linearGradient id="side"><stop stop-color="#40977e"/><stop offset="1" stop-color="#1e7567"/></linearGradient><g id="box">
<path d="M-72 0V19Q-72 23-68 25L-6 53Q0 56 6 53L68 25Q72 23 72 19V0" fill="url(#side)" stroke="#84ccb1"/><path d="M0 34V54L69 24Q72 22 72 19L72 0" fill="#185c54"/>
<path d="M-69 -4L-6 -32Q0 -35 6 -32L69 -4Q75 0 69 4L6 34Q0 37 -6 34L-69 4Q-75 0-69-4" fill="url(#top)" stroke="#d5f7e1"/>
<path d="M-59 16L-28 30" stroke="#1f6c5c" stroke-width="3.6" stroke-linecap="round"/><path d="M45 22l12-5" stroke="#b4f6bb" stroke-width="3" stroke-linecap="round"/></g></defs>
<g fill="none" stroke="url(#line)" stroke-width=".8">
${Array.from({length:12},(_,i)=>`<path d="M-10 ${24+i*12}L220 ${145+i*12}L470 ${17+i*12}"/><path d="M50 ${i*12}L210 ${i*12-81}L470 ${i*12+52}"/>`).join('')}
</g><g transform="translate(274 108)"><path d="M-108 0L0 -51 108 0 0 53Z" fill="#052d2d" opacity=".32" transform="translate(0,21)"/>
<use href="#box"/><use href="#box" y="-26"/><use href="#box" y="-52"/>
<g transform="translate(0 -52) scale(1 .54) rotate(-16)" fill="none" stroke="#217564" stroke-width="4.8" stroke-linecap="round"><path d="M-21 -6A22 22 0 1 1-18 13M-24-19L-22-4-9-6M0-12V0L9 6"/></g></g>
<g fill="#a2dfbc"><circle cx="156" cy="84" r="3"/><circle cx="380" cy="57" r="3"/><circle cx="345" cy="160" r="2.8"/></g></svg>`
const types={win:'Windows 目录',sftp:'局域网 SFTP',wsl:'WSL 目录',compose:'Docker 服务',export:'WSL 整机'},pages={home:'概览',jobs:'备份任务',history:'历史快照',logs:'运行日志',help:'使用与恢复'}
const words={ok:'成功',error:'失败',skip:'已跳过'},plans={manual:'手动',daily:'每天',weekly:'每周日',monthly:'每月 1 日'}
const btn=(a,s,cls='',id='',i='')=>`<button data-do="${a}" data-id="${e(id)}" class="${cls}">${i?icon(i,16):''}${s}</button>`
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
const join=j=>j.kind==='incoming'?'其他设备发送的仓库':j.kind==='sftp'?j.user+'@'+j.host+':'+j.port+'  '+j.src:j.kind==='win'||(!windows()&&j.kind==='compose')?j.src:j.distro+(j.kind==='export'?'  /  完整系统':'  ·  '+j.src)
const plan=j=>j.kind==='incoming'?'仅恢复':j.enabled?(plans[j.period]+(j.period==='manual'?'':' '+j.time)):'已停用'
const input=(id,value='',ph='',type='text',attr='')=>`<input id="${id}" value="${e(value)}" placeholder="${e(ph)}" type="${type}" ${attr}>`
const picker=(id,v,ph,disabled=false)=>`<div class="picker">${input(id,v,ph,'text',disabled?'disabled':'')}${disabled?'':btn('pick',icon('win'),'',id)}</div>`
let S={tasks:[],logs:[],distros:[],running:[],keys:[]},page='home',active='',timer,form={},busy=false,waiting=false,token=0,lastSnap='',filter=''
const job=id=>S.tasks.find(t=>t.id===id),keyed=j=>S.keys.includes(j.id)
const last=j=>S.logs.find(l=>l.id===j.id&&l.action==='备份')
function toast(s,bad=false){clearTimeout(timer);let t=$('toast');t.className=bad?'bad':'';t.textContent=String(s);t.hidden=false;timer=setTimeout(()=>t.hidden=true,bad?9500:4600)}
window.warnClose=()=>toast('请等待当前操作完成，再关闭窗口。')
function close(){if(!busy){$('overlay').hidden=true;$('overlay').innerHTML=''}}
function dialog(title,html,foot=''){const o=$('overlay');o.hidden=false;o.innerHTML=`<section class="modal" role="dialog" aria-modal="true"><div class="row"><h2>${title}</h2>${busy?'':btn('close',icon('close'),'ghost')}</div>${html}${foot?'<footer>'+foot+'</footer>':''}</section>`}
function wait(s,msg='正在处理本地数据，请勿关闭程序或断开磁盘。'){busy=true;dialog(s,`<div class="spinner"></div><p>${msg}</p>`)}
async function refresh(p=page){S=await api("state");page=p;render()}
function render(){
 types.win=windows()?'Windows 目录':'本机目录'
 repoBase=[S.base,'Repositories',''].join(S.separator)
 plainBase=[S.base,'Plain',''].join(S.separator)
 token++
 $('title').textContent=pages[page]
 $('nav').innerHTML=Object.keys(pages).slice(0,4).map(k=>btn('nav',icon(k)+pages[k]+(k==='jobs'?`<i>${S.tasks.length}</i>`:''),k===page?'active':'',k)).join('')
 $('helpBtn').innerHTML=icon('help')+'使用与恢复';$('helpBtn').className=page==='help'?'active':''
 $('status').innerHTML=`<div><i class="dot ${S.engine?'good':''}"></i>引擎${S.engine?'就绪':'缺失'}</div><div><i class="dot ${S.running.length?'good':''}"></i>${windows()?('WSL '+(S.running.length?'运行中':'未运行')):e(S.platform)+' · 本机'}</div>`
 $('actions').innerHTML=btn('refresh','刷新','ghost','','refresh')+(page==='history'?btn('external','打开外部仓库')+btn('import','接入已有仓库','primary','','plus'):page==='logs'||page==='help'?'':btn('new','新建任务','primary','win','plus'))
 $('view').innerHTML=({home:home,jobs:tasks,logs:logview,history:historyView,help:help})[page]()
}
function home(){
 let d=S.disk,free=d?size(d.free):'未连接',used=d?Math.max(.4,100*(1-d.free/d.total)):0
 let recent=S.tasks.slice().sort((a,b)=>(last(b)?.at||'').localeCompare(last(a)?.at||'')).slice(0,5)
 return `<div class="hero">${art}<div><div class="eyebrow">${icon('drive')} 默认备份位置　${e(S.platform)}</div>
 <div class="capacity"><strong>${free}</strong>${d?'<span>可用 / 共 '+size(d.total)+'</span>':''}</div>
 <div class="progress"><div style="width:${used}%"></div></div>
 <div class="baseRow">${btn('folder','<span>'+e(S.base)+'</span>'+icon('arrow',15),'','entry')}${btn('base','更改位置')}</div></div></div>
 <div class="summary">${[['jobs','备份任务',S.tasks.length],['clock','已开启计划',S.tasks.filter(j=>j.enabled&&j.period!=='manual').length],['checked','最近备份成功',S.tasks.filter(j=>last(j)?.status==='ok').length]].map(([i,l,v])=>`<div class="stat">${icon(i,17)}<span>${l}</span><b>${v}</b></div>`).join('')}</div>
 ${line('快速创建',windows()?btn('new','完整导出 WSL '+icon('next',14),'text','export'):btn('nav','查看备份指南 '+icon('next',14),'text','help'))}
 <div class="quick ${windows()?'':'unix'}">${[['win','本机、NAS 共享或同步目录'],['sftp','拉取 Mac、PC 或 NAS 文件'],['wsl','Ubuntu 内的代码和项目'],['compose','停服备份 Compose 项目目录']].filter(([k])=>windows()||k!=='wsl').map(([k,s])=>btn('new',`<div class="row">${ico(k)}<b>${types[k]}</b>${icon('arrow',16)}</div><small>${s}</small>`,'',k)).join('')}</div>
 ${line('最近任务',btn('nav','全部任务 '+icon('next',14),'text','jobs'))}
 ${!recent.length?empty('history','还没有备份任务','选择上面的来源，创建第一个备份。'):`<div class="panel">${recent.map(j=>`<div class="item">${ico(j.kind)}<div class="name"><b>${e(j.name)}</b><span class="path">${e(join(j))}</span></div><small>${e(last(j)?.at||plan(j))}</small>${last(j)?tag(words[last(j).status],last(j).status):tag('未运行')}${j.kind==='incoming'?btn('see','查看','',j.id):btn('run','备份','',j.id,'run')}</div>`).join('')}</div>`}`
}
function tasks(){
 return S.tasks.length?S.tasks.map(j=>`<div class="panel task"><div class="row">${ico(j.kind)}<div class="name"><b>${e(j.name)}</b><small>${types[j.kind]||'外部仓库'}　${j.plain?'普通文件夹':'加密'}　${e(plan(j))}　${j.keep?'保留 '+j.keep+' 份':'保留全部'}</small></div>${last(j)?tag(words[last(j).status],last(j).status):tag('未运行')}</div>
 <div class="details"><p><span>来源</span>${e(join(j))}</p><p><span>仓库</span>${e(j.repo)}</p></div>
 <div class="row"><div class="flex">${j.kind==='incoming'?btn('remove','移除','',j.id):btn('edit','编辑','',j.id)}${btn('folder',j.plain?'目录':'仓库','',j.id)}${keyed(j)?btn('keycopy','恢复密钥','',j.id):''}</div><div class="flex">${btn('see','历史快照','text',j.id)}${j.kind==='incoming'?'':btn('run','立即备份','primary',j.id,'run')}</div></div></div>`).join(''):empty('jobs','创建你的第一个任务','每项任务使用独立的存储目录。保存手动任务后，点击「立即备份」才会开始。',btn('new','新建任务','primary','win','plus'))
}
function historyView(){
 if(!S.tasks.length)return empty('history','暂无可查看的任务','新建任务，或使用离线保存的恢复密钥接入已有仓库。',btn('import','接入已有仓库'))
 if(!job(active))active=S.tasks[0].id
 const j=job(active)
 const seq=token
 setTimeout(async()=>{
 if(seq!==token)return
 try{
 const rows=await api('snapshots',{id:active})
 if(seq!==token)return
 $('snaps').innerHTML=rows.length?`<div class="panel">${rows.map(s=>`<div class="item">${ico('history')}<div class="name"><b>${e(new Date(s.time).toLocaleString('zh-CN',{hour12:false}))}</b><small>${e(s.short_id)}　${e(s.summary?.total_files_processed??'—')} 个文件</small></div><small>${size(s.summary?.total_bytes_processed||0)}</small>${j.plain?btn('browse','打开文件夹','',s.id):btn('restore','恢复到…','',s.id)}</div>`).join('')}</div>`:empty('history','尚未找到快照','请先完成一次备份，并确认备份盘已连接。')
 }catch(ex){if(seq===token)$('snaps').innerHTML=empty('history','暂时无法读取快照',e(ex),btn('refresh','重试'))}
 },0)
 return `<div class="toolbar"><select id="current">${options(Object.fromEntries(S.tasks.map(t=>[t.id,t.name])),active)}</select>${btn('check',j.plain?'校验文件':'校验仓库','',active)}${btn('folder',j.plain?'打开目录':'打开仓库','',active)}</div>
 <div class="hint">${e(j.repo)}<br>${j.plain?'打开对应日期的文件夹，复制需要的文件即可恢复。':'恢复时会自动创建新目录，保留原件。'}${j.kind==='export'?'完整导出只恢复为 Ubuntu.tar 文件。':''}</div>${line('快照记录')}<div id="snaps"><div class="spinner"></div></div>`
}
function logview(){
 const logs=S.logs.filter(l=>!filter||l.status===filter)
 return `<div class="toolbar"><select id="filter">${options({'':'全部结果',...words},filter)}</select>${tag('最近 300 条')}</div>`+(logs.length?`<div class="panel">${logs.map(l=>`<div class="log"><div class="row"><b>${e(l.name)}　·　${e(l.action)}</b><div class="flex"><small>${e(l.at)}</small>${tag(words[l.status],l.status)}</div></div><p>${e(l.detail)}</p></div>`).join('')}</div>`:empty('logs','暂无记录','保存任务或执行备份后，结果会显示在这里。'))
}
function help(){
 return `${lanHelp()}<div class="panel doc"><h3>01　选择来源与仓库</h3><p>加密任务使用独立的 Restic 仓库。默认位置为 ${e(repoBase)}任务名。首次备份扫描全部文件，后续重复内容会复用已有数据。请勿直接修改仓库文件。</p><p>计划任务仅在当前用户登录且电脑运行时执行。${windows()?'WSL 未启动时跳过对应任务。':S.platform==='macOS'?'使用当前用户的 launchd 定时运行。':'需要可用的 systemd 用户会话。'}</p>${btn('folder','打开默认位置','','entry','win')}${btn('folder','配置与日志','','data')}</div>
 <div class="panel doc"><h3>02　把恢复密码单独保存</h3><p>首次初始化仓库时，程序会在桌面「备份恢复密钥」中创建任务子目录，内含明文恢复密码和任务配置。请完整复制到离线介质，妥善保管，不要与仓库放在一起。密码全部丢失后无法恢复。</p><p>自动运行使用的本机密码文件位于 ${e(S.keydir)} 。请避免把桌面密钥目录同步到云端。</p>${btn('folder','查看桌面密钥目录','','keys','win')}</div>
 <div class="panel doc"><h3>03　验证与恢复</h3><p>在「历史快照」选择任务，校验仓库后按时间选择版本，指定新的恢复位置。${windows()?'WSL 目录与 Docker 服务恢复至 Linux 路径。整机导出恢复为 tar 文件，需另行导入。':'本机及 Docker 任务均恢复到所选文件夹。'}恢复内容为明文。</p><p>重装后，使用「接入已有仓库」选择含 任务.json 和 恢复密码.txt 的可信目录，再指定仓库位置。默认不会重新启用计划。</p>${btn('import','接入已有仓库')}</div>
 <div class="hint warn">Docker 服务备份会短暂停止当前 Compose 项目正在运行的容器，仅收录项目目录中的文件。命名卷、外部挂载等需另行备份。本机目录任务自动排除 VHD、VHDX 和「备份恢复密钥」目录。</div>`
}
let repoBase=''
function incomingDialog(){
 dialog('打开外部仓库',`<p>适用于其他电脑通过发送工具创建的 Restic 仓库。普通日期目录请直接在资源管理器打开。</p>
 <label>显示名称</label>${input('externalName','','例如 Mac 文档')}
 <label>接收到的仓库　<small>选择含 config 的目录</small></label>${picker('externalRepo','',repoBase+'MacDocs')}
 <label>本机 Restic 密码文件路径</label>${picker('externalKey','',S.desktop+S.separator+'MacDocs.txt')}
 <div class="hint">请从发送端单独取回密码文件。这里仅填写本机文件路径，请勿输入密码内容。接入后仅查看、校验和恢复，不创建备份计划。请在对端未写入或清理时读取。</div>`,cancel()+btn('incoming','验证并打开','primary'))
}
let plainBase=''
const defaultBase=()=>val('storage')==='plain'?plainBase:repoBase
function networkFields(f,frozen){
 return `<div class="fields"><div><label>对端局域网 IPv4</label>${input('host',f.host,'192.168.1.20','text',frozen?'disabled':'')}</div><div><label>SSH 端口</label>${input('port',f.port||22,'','number',frozen?'disabled':'min="1" max="65535"')}</div><div><label>SSH 用户</label>${input('user',f.user,'账号名','text',frozen?'disabled':'')}</div></div>
 <label>对端目录　<small>Windows 可填 /D:/Projects</small></label>${input('src',f.src,'/Users/me/Documents','text',frozen?'disabled':'')}
 <label>本机 SSH 私钥路径　<small>只填路径，不要粘贴私钥内容</small></label>${picker('identity',f.identity,homePath('.ssh','backup_ed25519'))}
 <label>对端 Ed25519 主机指纹　<small>在对端核对后填写</small></label><div class="picker">${input('fingerprint',f.fingerprint,'SHA256:…')}${btn('probe','测试连接','test')}</div><p id="probeResult"></p>`
}
function storageField(f,mode,off,frozen){
 return `${mode?`<label>保存方式</label><select id="storage" ${off}>${options({encrypted:'加密仓库 · Restic',plain:'不加密 · 每次保存独立日期目录'},f.plain?'plain':'encrypted')}</select>`:''}
 <label>保存位置　<small>${mode?'可填 NAS 共享子目录或云盘本地同步目录':'每个任务使用独立的空目录'}</small></label>${picker('repo',f.repo,(f.plain?plainBase:repoBase)+'任务名',frozen)}
 <div class="hint warn" id="plainNote" ${f.plain?'':'hidden'}>任何有权限的人都能直接打开文件。每次完整复制，保留全部日期目录。请手动管理空间。</div>`
}
function lanHelp(){return `<div class="panel doc"><h3>局域网互传与 NAS</h3><p>拉取其他设备的文件，选择「局域网 SFTP」，填写对方的局域网 IPv4、账号、Ed25519 主机指纹和本机私钥文件路径。请先点「测试连接」。发送端工具和使用示例见程序目录「docs/network.zh-CN.md」。</p><p>本机目录可以使用已挂载的 NAS 共享或云客户端的本地同步目录。请确认云端上传完成。普通文件夹按日期保留完整副本，手动管理磁盘空间。加密模式使用 Restic。</p>${btn('new','新建局域网任务','primary','sftp','sftp')}${btn('external','打开外部仓库')}${btn('folder','查看发送工具与指南','','program')}</div>`}
const cancel=()=>btn('close','取消')
const val=id=>$(id)?.value.trim()||''
function edit(k,j){
 const frozen=j&&(keyed(j)||j.plain)
 form=j?{...j}:{id:'',kind:k,name:'',src:'',distro:S.distros.includes('Ubuntu')?'Ubuntu':S.distros[0]||'Ubuntu',repo:'',period:'manual',time:'20:00',keep:0,enabled:true,excludes:''}
 const f=form,off=frozen?'disabled':'',full=k==='export',net=k==='sftp',mode=net||k==='win'
 dialog(j?'编辑任务':'新建备份任务',`${j?`<p>${types[k]}</p>`:`<div class="types ${windows()?'':'unix'}">${Object.keys(types).filter(t=>windows()||!["wsl","export"].includes(t)).map(t=>btn('new',types[t],k===t?'chosen':'',t,t)).join('')}</div>`}
 <div class="fields"><div><label>任务名称</label>${input('name',f.name,'例如 个人项目','text','maxlength="60"')}</div>${mode||!windows()?'':`<div><label>WSL 发行版</label><select id="distro" ${off}>${options(Object.fromEntries([...S.distros,f.distro].map(d=>[d,d])),f.distro)}</select></div>`}</div>
 ${full?'':net?networkFields(f,frozen):`<label>${k==='compose'?'Compose 项目目录':k==='win'?'本机源目录':'Linux 源目录'}</label>${k==='win'||!windows()?picker('src',f.src,homePath('Projects'),frozen):input('src',f.src,k==='compose'?'/root/infra/服务名':'/root/workspace','text',off)}`}
 ${storageField(f,mode,off,frozen)}
 <div class="fields"><div><label>运行频率</label><select id="period" ${full?'disabled':''}>${options(plans,f.period)}</select></div><div><label>本地时间</label>${input('time',f.time,'','time',f.period==='manual'?'disabled':'')}</div><div><label>保留份数　<small>0 为永久</small></label>${input('keep',f.keep,'','number',f.plain?'disabled':'min="0" max="10000"')}</div></div>
 <label class="flex" id="enableRow" ${f.period==='manual'?'hidden':''}><input id="enabled" type="checkbox" ${f.enabled?'checked':''}>启用计划，当前用户登录时执行</label>
 ${full?'':`<details class="more" ${f.excludes?'open':''}><summary>排除文件与目录</summary><div class="row"><label>每行一条，支持通配符</label>${btn('template','添加开发缓存规则','text')}</div><textarea rows="3" id="excludes" placeholder="例如 node_modules">${e(f.excludes)}</textarea></details>`}
 <div class="hint ${['compose','export'].includes(k)?'warn':''}">${({sftp:'SSH 传输始终加密。请使用专用密钥。遇到链接或不支持的文件名时请手动排除。',win:'自动排除 VHD、VHDX 和桌面恢复密钥目录。',wsl:'请先启动 Ubuntu，未运行时任务将跳过。',compose:'会暂停此项目中正在运行的容器，备份后重新启动。只包含项目目录，外部挂载与命名卷需另行备份。',export:'仅手动运行。请先启动发行版并停止写入数据的服务，导出期间保持空闲。恢复得到 Ubuntu.tar。'})[k]}加密任务首次初始化时会在桌面保存明文恢复密码。</div>
 <div class="hint warn" id="prune" ${f.keep?'':'hidden'}>保留份数至少为 2。成功备份后，超出份数的旧快照将永久删除。</div>`,
 (j?btn('remove','移除任务','danger',j.id):'')+cancel()+btn('save','保存任务','primary'))
 $('repo').dataset.auto=j?'no':'yes'
 $('name').focus()
}
document.addEventListener('input',ev=>{
 const id=ev.target.id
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
 $('repo').placeholder=defaultBase()+'任务名'
 if($('repo').dataset.auto==='yes')$('name').dispatchEvent(new Event('input',{bubbles:true}))
 break}
 case 'current':active=val('current');render();break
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
 if(op==='reconnect')active=r
 await refresh(op==='remove'?'jobs':op==='reconnect'?'history':page)
 if(op==='restore'||op==='check')dialog('操作完成',`<p>${e(r)}</p>`,btn('close','完成','primary'))
 else toast(op==='remove'?'已移除任务，保留仓库与密钥':op==='reconnect'?'已接入任务，请校验仓库':r)
 }catch(ex){
 busy=false;close();await refresh()
 dialog('未能完成操作',`<p>${e(ex)}</p>`,btn('close','知道了'))
 }
}
document.addEventListener('keydown',ev=>{if(ev.key==='Escape'&&!waiting)close()})
document.addEventListener('click',async ev=>{
 const b=ev.target.closest('[data-do]')
 if(!b||busy||waiting||(!$('overlay').hidden&&!b.closest('#overlay')))return
 const a=b.dataset.do,id=b.dataset.id,j=job(id)
 waiting=true;b.disabled=true
 try{
 switch(a){
 case 'nav':case 'help':page=id||'help';render();document.querySelector('main').scrollTop=0;break
 case 'refresh':await refresh();break
 case 'new':edit(id);break
 case 'edit':edit(j.kind,j);break
 case 'close':close();break
 case 'folder':await api('open',{id});break
 case 'base':{
 const path=await api('pick')
 if(path){await api('setbase',{path});await refresh();toast('已更新默认位置，仅影响新任务')}
 break}
 case 'pick':{
 const s=await api('pick',{file:id==='externalKey'||id==='identity'})
 if(s){$(id).value=s;$(id).dispatchEvent(new Event('input',{bubbles:true}))}
 break}
 case 'template':$('excludes').value=Array.from(new Set([...val('excludes').split('\n'),'node_modules','.venv','__pycache__','target'].filter(Boolean))).join('\n');break
 case 'probe':{
 $('probeResult').textContent='正在验证主机和目录…'
 try{$('probeResult').textContent=await api('probe',readForm())}catch(ex){$('probeResult').textContent=String(ex)}
 break}
 case 'browse':await api('showplain',{id:active,snapshot:id});break
 case 'save':{
 const data=readForm()
 if(!data.name)throw '请填写任务名称'
 if(!data.src&&data.kind!=='export')throw '请填写来源目录'
 if(!Number.isInteger(data.keep)||data.keep<0||data.keep===1||data.keep>10000)throw '保留份数请填 0 或 2 至 10000 的整数'
 if(data.keep&&!$('prune').querySelector('input')){
 $('prune').insertAdjacentHTML('beforeend','<label class="flex"><input type="checkbox" id="confirmPrune">确认自动清理超出保留数量的旧快照</label>')
 }
 if(data.keep&&!$('confirmPrune').checked){$('prune').scrollIntoView();throw '请先确认旧快照的清理规则'}
 await api('save',data);close();await refresh('jobs');toast('任务已保存');break}
 case 'remove':dialog('移除任务',`<p>移除「${e(j.name)}」及其计划？仓库、快照和恢复密钥都会保留。</p>`,cancel()+btn('delete','确认移除','danger',id));break
 case 'delete':await perform('remove',{id},'正在移除任务');break
 case 'keycopy':await perform('keycopy',{id},'正在检查桌面密码副本');break
 case 'see':active=id;page='history';render();break
 case 'run':dialog('立即备份',`<p><b>${e(j.name)}</b><br>${e(join(j))}<br>→ ${e(j.repo)}</p>${j.plain?'<div class="hint warn">本次将明文保存到独立日期目录，不需要恢复密码。</div>':!keyed(j)?'<div class="hint">将自动生成密码，并将明文副本保存至桌面「备份恢复密钥」。请另存一份到离线设备。</div>':''}${j.kind==='compose'?'<div class="hint warn">将停止此项目中正在运行的容器，备份目录后尝试启动这些容器。命名卷和外部挂载不包含在内。</div>':''}${j.kind==='export'?'<div class="hint warn">请先停止有写入的服务，导出期间不要更改文件。导出可能耗时较长。</div>':''}${j.keep?`<div class="hint warn">成功后只保留最近 ${j.keep} 份本任务快照。</div>`:''}`,cancel()+btn('backup','开始备份','primary',id));break
 case 'backup':await perform(a,{id},j.plain?'正在复制并逐个校验文件':'正在加密备份');break
 case 'check':await perform(a,{id},'正在读取并校验全部数据');break
 case 'restore':{
 const t=job(active);lastSnap=id
 dialog('恢复快照',`<p>${e(t.name)}　·　${e(id.slice(0,8))}</p><label>恢复到${isLin(t)?' Linux':' '+e(S.platform)} 目录</label>${isLin(t)?input('target','','/root/restored'):picker('target','',homePath('Restored'))}<div class="hint warn">将在所选位置新建 Restore- 开头的目录，恢复并校验其中的文件。恢复后的数据为明文，请妥善保管。</div>`,cancel()+btn('recover','开始恢复','primary'));break}
 case 'recover':if(!val('target'))throw '请填写恢复目录'
 await perform('restore',{id:active,snapshot:lastSnap,target:val('target')},'正在恢复并校验文件');break
 case 'external':incomingDialog();break
 case 'incoming':{
 const r=await api('incoming',{name:val('externalName'),repo:val('externalRepo'),identity:val('externalKey')});active=r;close();await refresh('history');toast('已打开外部仓库');break}
 case 'import':dialog('接入已有仓库',`<label>可信的恢复密钥子目录</label>${picker('keyfolder','','包含 任务.json 和 恢复密码.txt 的文件夹')}<label>仓库现在的位置</label>${picker('move','','未迁移可留空')}${windows()?'<label>WSL 发行版名称</label>'+input('distribution','','仅在发行版更名时填写'):''}<div class="hint">恢复密钥将复制到当前用户本机目录，任务按手动模式接入。请随后校验仓库。</div>`,cancel()+btn('connect','接入','primary'));break
 case 'connect':{
 const r=await api('reconnect',{folder:val('keyfolder'),repo:val('move'),distro:val('distribution')});active=r;close();await refresh('history');toast('已接入任务，请校验仓库');break}
 }
 }catch(ex){toast(ex,true)}finally{waiting=false;b.disabled=false}
})
refresh().catch(ex=>{$('view').textContent='无法读取本地任务。'+ex;toast(ex,true)})
