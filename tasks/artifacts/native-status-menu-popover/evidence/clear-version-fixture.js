(() => {
  if(location.search!=='?status-menu=1') throw Error('wrong window');
  const original=window.fetch;
  window.__glassFixtureHits=0;
  window.fetch=function(input,options) {
    if(String(input).includes('check_app_update')) {
      window.__glassFixtureHits++;
      return Promise.resolve(new Response(JSON.stringify({status:'available',version:'9.9.9'}),{headers:{'Content-Type':'application/json','Tauri-Response':'ok'}}));
    }
    return original.call(this,input,options);
  };
  try { document.querySelector('nav button').click(); }
  finally { window.fetch=original; }
  return JSON.stringify({simulated:true,fetchRestored:window.fetch===original,hits:window.__glassFixtureHits});
})()