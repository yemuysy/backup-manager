'use strict'
// One preference surface. macOS hosts it in a single, on-demand window.
;(()=>{
 const find=id=>document.getElementById(id)
 const native=document.body.id==='settingsPage'
 const invoke=window.__TAURI__.core.invoke
 const task=(op,x={})=>invoke('invoke_task',{op,x,language:locale})
 const pane=document.createElement(native?'section':'dialog')
 pane.id='settingsDialog'
 pane.setAttribute('aria-labelledby','settingsTitle')
 pane.innerHTML=`
  <h1 id="settingsTitle" data-msg="settingsTitle"></h1>
  <h2 data-msg="general"></h2>
  <div class="preferenceGroup">
   <div class="row"><label for="language" data-msg="language"></label>
    <select id="language" autofocus>
     <option value="system" data-msg="system"></option>
     <option value="zh-CN" lang="zh-CN">简体中文</option>
     <option value="en" lang="en">English</option>
    </select>
   </div>
   <div id="languageFailure" class="failure" role="alert" hidden>
    <span data-msg="languageError"></span> <span data-msg="languageReason"></span>
    <button id="retryLanguage" data-msg="retry"></button>
   </div>
   <div class="folderSetting">
    <div class="row"><h3 data-msg="defaultFolder"></h3><button id="changeFolder" data-msg="changeLocation"></button></div>
    <p id="folderName" dir="auto"></p>
    <p data-msg="folderHint"></p>
    <p id="folderStatus" role="status" hidden></p>
   </div>
  </div>
  <h2 data-msg="releaseSection"></h2>
  <div class="preferenceGroup">
   <div class="row"><span id="installedVersion"></span>
    <button id="checkRelease" data-msg="releaseCheck"></button>
   </div>
   <p data-msg="releaseManual"></p><code id="releaseURL"></code>
   <p id="releaseStatus" role="status" hidden></p>
   <p id="releaseTip" data-msg="releaseTip" hidden></p>
   <div id="versionActions" class="flex" hidden>
    <button id="download" data-msg="releaseOpen" hidden></button>
    <button id="rollback" data-msg="releaseRollback"></button>
   </div>
  </div>
  <footer><button id="dismissSettings" class="primary" data-msg="done"></button></footer>`
 document.body.append(pane)
 let previous,meta,release,status,failedSelection,loading=false,writing=false
 const lang=find('language'),folder=find('changeFolder'),check=find('checkRelease')
 function showRelease(){
   find('installedVersion').textContent=meta?tr('releaseCurrent',{version:meta.version}):tr('loading')
   find('releaseURL').textContent=meta?'https://github.com/'+meta.repo+'/releases':''
   const win=Boolean(meta?.windows),output=find('releaseStatus')
   find('releaseTip').hidden=find('versionActions').hidden=!win||status==='releaseStarted'
   find('download').hidden=!(win&&release?.newer&&release.bytes)
   output.className=status==='releaseError'?'failure':''
   output.hidden=!status
   output.textContent=status?tr(status):''
   if(release&&['releaseLatest','releaseNone'].includes(status)){
     output.textContent+='  '+release.latest+(win&&release.bytes?' · '+(release.bytes/1048576).toFixed(1)+' MiB':'')+'\n'+(release.notes||'')
   }
   check.disabled=loading||status==='releaseStarted'
 }
 function paint(){
   for(const label of pane.querySelectorAll('[data-msg]'))label.textContent=tr(label.dataset.msg)
   lang.value=preference
   if(native){
     document.documentElement.lang=locale
     document.title=tr('settingsTitle')
     invoke('set_language',{language:locale}).catch(console.warn)
   }
   showRelease()
 }
 function applyLanguage(value){
   if(!supportedLanguages.includes(value))return
   try{
     localStorage.setItem(languageKey,value)
   }catch{
     failedSelection=value
     lang.value=preference
     find('languageFailure').hidden=false
     return
   }
   preference=value
   locale=resolveLanguage(preference)
   find('languageFailure').hidden=true
   folderStatus.hidden=true
   if(!native)applyPreferences()
   paint()
   lang.focus()
 }
 lang.onchange=()=>applyLanguage(lang.value)
 find('retryLanguage').onclick=()=>applyLanguage(failedSelection)
 window.addEventListener('languagechange',()=>{
   if(preference!=='system')return
   locale=resolveLanguage(preference)
   if(!native)applyPreferences()
   paint()
 })
 window.addEventListener('storage',event=>{
   if(event.key!==languageKey)return
   preference=preferredLanguage()
   locale=resolveLanguage(preference)
   if(!native)applyPreferences()
   paint()
 })
 const folderStatus=find('folderStatus')
 function folderFailure(key,reason){
   folderStatus.className='failure'
   folderStatus.hidden=false
   folderStatus.textContent=tr(key)+' '+String(reason)
 }
 folder.onclick=async()=>{
   writing=true
   folder.disabled=true
   folderStatus.hidden=true
   try{
     const path=await task('pick')
     if(!path)return
     await task('setbase',{path})
     find('folderName').textContent=path
     if(native)await invoke('settings_event',{close:false})
     else applyPreferences(await task('preferences'))
     folderStatus.className=''
     folderStatus.textContent=tr('defaultChanged')
     folderStatus.hidden=false
   }catch(error){folderFailure('folderError',error)}
   finally{writing=false;folder.disabled=false;folder.focus()}
 }
 async function versionInfo(request){
   if(loading)return
   loading=true
   status=request?'releaseChecking':''
   release=null
   showRelease()
   try{
     meta=await invoke('release_info',{check:false})
     if(request){
       release=await invoke('release_info',{check:true})
       status=release.newer?'releaseLatest':'releaseNone'
     }
   }catch{status='releaseError'}
   finally{loading=false;showRelease()}
 }
 check.onclick=()=>versionInfo(true)
 async function runVersion(rollback){
   if(loading||!confirm(tr('releaseConfirm')+'\n'+tr('releaseTip')))return
   try{
     await invoke('release_task',{rollback,zh:locale==='zh-CN',version:rollback?'':release.latest})
     status='releaseStarted'
   }catch{status='releaseError'}
   showRelease()
 }
 find('download').onclick=()=>runVersion(false)
 find('rollback').onclick=()=>runVersion(true)
 async function open(){
   if(!native&&pane.open){lang.focus();return}
   if(!native){
     const focus=document.activeElement
     previous={focus,id:focus.id,position:[...document.querySelectorAll('#sidebar button,main button,main summary')].indexOf(focus)}
   }
   find('languageFailure').hidden=folderStatus.hidden=true
   find('folderName').textContent=tr('loading')
   paint()
   if(!native)pane.showModal()
   pane.scrollTop=0
   lang.focus()
   versionInfo(false)
   folder.disabled=true
   try{
     find('folderName').textContent=(await task('preferences')).base
   }catch(error){
     find('folderName').textContent='—'
     folderFailure('preferencesError',error)
   }finally{folder.disabled=false}
 }
 function dismiss(){
   if(writing)return
   if(native)invoke('settings_event',{close:true}).catch(console.warn)
   else pane.close()
 }
 find('dismissSettings').onclick=dismiss
 if(native){
   document.addEventListener('keydown',ev=>{if(ev.key==='Escape')dismiss()})
   open()
 }else{
   window.openPreferences=open
   find('settingsButton').onclick=open
   pane.addEventListener('cancel',ev=>{if(writing)ev.preventDefault()})
   pane.addEventListener('close',()=>{
     const {focus,id,position}=previous
     const restore=focus.isConnected?focus:find(id)||document.querySelectorAll('#sidebar button,main button,main summary')[position]
     restore?.focus({preventScroll:true})
   })
   document.addEventListener('keydown',ev=>{
     if(ev.ctrlKey&&!ev.altKey&&!ev.shiftKey&&!ev.metaKey&&ev.key===','&&S.platform!=='macOS'){
       ev.preventDefault()
       if(!ev.repeat)open()
     }
   })
 }
})()
