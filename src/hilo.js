// Un hilo: el mismo programa en otra máquina, que solo corre una función con copias de los datos.
async function luxHilo(motor,programa,f,datos,es,base,MAL){
  const D=new TextDecoder,E=new TextEncoder;let m,p;
  const txt=a=>D.decode(new Uint8Array(m.memory.buffer,a+8,new DataView(m.memory.buffer).getUint32(a,true))),
  mete=s=>{const b=E.encode(s),a=m.pide(b.length);new Uint8Array(m.memory.buffer,a+8,b.length).set(b);return a},
  falla=t=>{m.lanza(0xFFF90000n<<32n|BigInt(mete(t)));return mete('null')},nada=()=>{},nulo=()=>mete('null');
  const h={crea:()=>0,pon:nada,lee:()=>mete(''),oye:nada,ve:nada,di:nada,cada:nada,ir:nada,puente:nulo,juega:nulo,hila:nulo,estado:nada,deja:nada,trae:()=>0,cifra:nulo,
    mundo:q=>{const d=new Date,z=n=>String(n).padStart(2,'0');return mete(q>2?'null':q?JSON.stringify({_:es?'Fecha':'Date',[es?'reloj':'clock']:z(d.getHours())+':'+z(d.getMinutes()),[es?'momento':'moment']:+d}):String(Math.random()))},
    llama:(q,a)=>{
      if(!base)return falla(es?'Aquí un hilo no puede hablar con el servidor.':'A thread cannot reach the server here.');
      try{const x=new XMLHttpRequest;x.open('POST',base+txt(q),false);x.setRequestHeader('Content-Type','application/json');x.send(txt(a));if(x.status<300)return mete(x.responseText);return falla(JSON.parse(x.responseText).error)}catch{return falla(es?'No se pudo hablar con el servidor.':'Could not reach the server.')}
    }};
  try{
    m=(await WebAssembly.instantiate(motor,{})).instance.exports;p=(await WebAssembly.instantiate(programa,{m,h})).instance.exports;p.hila();
    const t=txt(Number(p['s:'+f](m.de_json(mete(datos)))&0xffffffffn)),l=m.linea(),c=m.olvida();
    return c?{e:c==6?txt(Number(m.motivo()&0xffffffffn)):MAL[c]+(es?' Fue en el hilo, línea ':' In the thread, line ')+l+'.'}:{t}
  }catch(e){return{e:e instanceof RangeError?(es?'Una función se llama a sí misma sin parar.':'A function calls itself forever.'):String(e)}}
}
// En otro núcleo si se puede; si el navegador no deja, aquí mismo.
function luxHila(...a){
  let w;const p=new Promise(r=>{
    const aqui=()=>setTimeout(()=>luxHilo(...a).then(r));
    try{w=new Worker(URL.createObjectURL(new Blob(['onmessage=async e=>postMessage(await('+luxHilo+')(...e.data))'],{type:'text/javascript'})));w.onmessage=e=>{w.terminate();w=0;r(e.data)};w.onerror=e=>{e.preventDefault();w=0;aqui()};w.postMessage(a)}catch{aqui()}
  });
  return{p,corta(){w&&w.terminate()}}
}
