(async function(){
 const report={}; const sleep=ms=>new Promise(r=>setTimeout(r,ms))
 const click=async selector=>{document.querySelector(selector).click();await sleep(80)}
 try{
 for(let n=0;n<100&&!document.querySelector('.hero');n++)await sleep(100)
 await click('#settingsButton')
 const language=document.querySelector('#language')
 const original=language.value
 const change=async code=>{
   if(!document.querySelector('#settingsDialog').open)await click('#settingsButton')
   if(!document.querySelector('#settingsDialog').open)throw Error('Cannot open Settings')
   language.value=code
   language.dispatchEvent(new Event('change',{bubbles:true}))
   await sleep(90)
   const pane=document.querySelector('#settingsDialog')
   if(!document.querySelector('#checkRelease').textContent || pane.scrollWidth>pane.clientWidth+1)throw Error('Settings layout')
   await click('#dismissSettings')
 }
 report.languages=[]
 for(const [code,heading,label] of [['en','Overview','New task'],['zh-CN','概览','新建任务']]){
   await change(code)
   if(document.documentElement.lang!==code||document.querySelector('#title').textContent!==heading ||
     document.querySelector('#actions [data-do=new]').textContent!==label ||
     localStorage.getItem('backup-manager.language')!==code)throw Error('Language switch failed '+code)
   await click('[data-do=new][data-id=sftp]')
   const form=document.querySelector('.modal')
   if(!form.innerText.includes(code==='en'?'Test connection':'测试连接')||form.scrollWidth>form.clientWidth+1)throw Error('SFTP form '+code)
   await click('#overlay [data-do=save]')
   const error=document.querySelector('#toast')
   if(error.textContent!==(code==='en'?'Enter a task name.':'请填写任务名称'))throw Error('Validation '+code)
   error.hidden=true
   await click('#overlay [data-do=close]')
   const main=document.querySelector('main')
   for (const section of ['jobs','logs','help','history','home']) {
     await click(section==='help'?'#helpBtn':'[data-do=nav][data-id="'+section+'"]')
     if(main.scrollWidth>main.clientWidth+1)throw Error('Layout '+section+' '+code)
   }
   report.languages.push(code)
 }
 await change(original)
 report.home=document.querySelector('.hero').innerText
 report.width=document.querySelector('main').clientWidth
 report.height=window.innerHeight
 report.overflow=document.querySelector('main').scrollWidth-report.width
 report.tiles=document.querySelectorAll('.quick button').length
 for(let k of (report.tiles===4?['win','sftp','wsl','compose','export']:['win','sftp','compose'])){
 await click(`[data-do=new][data-id="${k}"]`)
 document.querySelector('#name').value='临时任务'
 document.querySelector('#name').dispatchEvent(new Event('input',{bubbles:true}))
 if(k==='sftp'||k==='win'){
 const el=document.querySelector('#storage');el.value='plain';el.dispatchEvent(new Event('change',{bubbles:true}));report[k+'Plain']=document.querySelector('#repo').value
 }
 report[k]=[document.querySelector('.chosen').innerText,document.querySelector('#repo').value]
 await click('#overlay [data-do=close]')
 }
 for(let p of ['jobs','logs','help','history']){
 await click(p==='help'?'#helpBtn':`[data-do=nav][data-id="${p}"]`)
 report[p]=document.querySelector('#view').innerText.slice(0,38)
 }
 for(let n=0;n<100&&document.querySelector('#snaps .spinner');n++)await sleep(100)
 if(document.querySelector('[data-do=restore]')){
 await click('[data-do=restore]')
 report.restore=document.querySelector('.modal h2').innerText
 }
 report.error=document.querySelector('#toast').innerText
 }catch(e){report.exception=String(e);report.content=document.body.innerText.slice(0,180)}
 await window.__TAURI__.core.invoke('invoke_task',{op:'qaReport',x:report})
})()
