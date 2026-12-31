const { chromium } = require('playwright-core')
const assert = require('node:assert/strict')
;(async () => {
 const browser=await chromium.launch({channel:'chrome',headless:true})
 try {
  const page=await browser.newPage({viewport:{width:1280,height:830},locale:'pt-PT'})
  page.setDefaultTimeout(9000)
  page.on("pageerror", e=>console.log("UI exception",e.message.slice(0,150)))
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:8123/')?route.continue():route.abort())
  await page.addInitScript(()=>{
   let done
   window.binsReady=new Promise(r=>{done=r}); window.finishBoot=done
   window.calls=[]
   const tool={installed:true,version:'2026.12.31'}
   const settings={language:'pt',theme:'dark',defaultFormat:'video',defaultQuality:'best',downloadDirectory:'Downloads',sponsorblockMark:[],sponsorblockRemove:[],rightsNoticeAccepted:true,parallelDownloads:2}
   window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:()=>{}}
   window.__TAURI_INTERNALS__={transformCallback:()=>1,unregisterCallback:()=>{},invoke:async command=>{
     window.calls.push(command)
     switch(command){
       case 'get_settings':return settings
       case 'get_queue': case 'list_watched_playlists': case 'list_schedules':case 'check_watched_playlists':return []
       case 'get_binary_versions':await window.binsReady;return {appVersion:'1.3.2',ytdlp:tool,ffmpeg:tool,ffprobe:tool}
       case 'get_download_stats':return {bytes:0,files:0}
       case 'check_ytdlp_update':return {updateAvailable:false}
       case 'app_check_update':
         if (window.scenario==='offline') throw 'offline'
         if (window.scenario==='future') return {current:'1.3.2',available:true,version:'1.3.3',notes:'Simulação de actualização'}
         return {current:'1.3.2',available:false}
       case 'app_install_update':throw 'test: installation intercepted'
       default:return false
     }
   }}
  })
  await page.goto('http://127.0.0.1:8123/')
  await page.getByText(/v1\.3\.2 · danielpro.dev/).waitFor()
  await page.getByText('Acerca de',{exact:true}).first().click()
  await page.getByText('1.3.2',{exact:true}).first().waitFor()
  assert(!((await page.locator('body').innerText()).includes('1.3.0')))
  console.log('OK sidebar and About while awaiting native version')
  await page.evaluate(()=>window.finishBoot())
  await page.waitForFunction(()=>window.calls.includes('app_check_update'))
  const check=page.getByRole('button',{name:'Procurar atualizações'})
  await check.click()
  await page.getByText('Tem a versão mais recente (1.3.2).').waitFor()
  console.log('OK startup check, manual check, current version')
  await page.evaluate(()=>{window.scenario='offline'})
  await check.click()
  await page.getByText(/Não foi possível procurar atualizações/).waitFor()
  console.log('OK offline message and retry')
  await page.evaluate(()=>{window.scenario='future'})
  await check.click()
  await page.getByText('Simulação de actualização').waitFor()
  await page.getByRole('button',{name:'Instalar 1.3.3'}).click()
  await page.getByText('test: installation intercepted').waitFor()
  console.log('OK simulated newer version, notes and explicit install command')
 } finally {await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})