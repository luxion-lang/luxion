// Un servidor de mentiritas para la página de prueba: el mismo programa .lxp, pero dentro del navegador.
async function servidorDePrueba(motor,programa,guardado,cifra,avisa){
  const D=new TextDecoder,E=new TextEncoder;let m,estado=200,vivos={},cambio=0,oyen=new Set,relojes=[],hilos=[],prox,pend,tarde,p,turno=Promise.resolve();
  const txt=a=>D.decode(new Uint8Array(m.memory.buffer,a+8,new DataView(m.memory.buffer).getUint32(a,true))),
  mete=s=>{const b=E.encode(s),a=m.pide(b.length);new Uint8Array(m.memory.buffer,a+8,b.length).set(b);return a},nada=()=>{},nulo=()=>mete('null');
  const h={crea:()=>0,pon:nada,lee:()=>mete(''),oye:nada,ve:nada,di:(q,a)=>avisa(txt(a-8)),cada:(ms,f,c)=>ms==-2?pend=[hilos[prox],f,c]:relojes.push(setInterval(()=>{turno=turno.then(()=>{try{p.t.get(f)(c)}catch{}fin()})},Math.max(ms,25))),ir:nada,llama:nulo,puente:nulo,juega:nulo,hila:(q,a)=>{const v=JSON.parse(txt(a));if(q==6)return mete(String(hilos.push(luxHila(motor,programa,v[0],JSON.stringify(v[1]),true,'',['','Se esperaba un número.','No se puede dividir entre cero.','Se esperaba una lista.','No se le puede añadir eso.','La repetición no termina nunca.','','No existe ese dato.','Las medidas no cuadran.']))-1));if(q==7)return mete(String(hilos.push({p:new Promise(r=>setTimeout(r,v[0]*1000,{t:'null'}))})-1));if(q==9)prox=v[0];if(q==10)tarde=txt(a);if(q==8){const r=hilos[v[0]].r;if(r.e!=null){m.lanza(0xFFF90000n<<32n|BigInt(mete(r.e)));return mete('null')}return mete(r.t)}return mete('null')},mundo:q=>{const d=new Date;return mete(q?JSON.stringify({_:'Fecha',fecha:d.getDate()+'/'+(d.getMonth()+1)+'/'+d.getFullYear(),reloj:d.toTimeString().slice(0,5),dia:d.getDate(),mes:d.getMonth()+1,'año':d.getFullYear(),hora:d.getHours(),minuto:d.getMinutes(),segundo:d.getSeconds(),semana:d.toLocaleDateString('es',{weekday:'long'}),momento:+d}):String(Math.random()))},
    estado:k=>{estado=k},trae:a=>{const v=guardado.get(txt(a));return v==null?0:mete(v)},deja:(a,b)=>{const k=txt(a);if(k[0]=='='){vivos[k.slice(1)]=JSON.parse(txt(b));cambio=1}else guardado.set(k,txt(b))},cifra:(q,a,b)=>{if(q<3)return mete(cifra(q,txt(a),txt(b)));m.lanza(0xFFF90000n<<32n|BigInt(mete('En la página de prueba no se puede pedir a internet.')));return mete('null')}};
  m=(await WebAssembly.instantiate(motor,{})).instance.exports;
  p=(await WebAssembly.instantiate(programa,{m,h})).instance.exports;
  const fin=()=>{const l=m.linea(),c=m.olvida(),t=c==6?txt(Number(m.motivo()&0xffffffffn)):'El servidor falló en la línea '+l+'.';p.pinta();m.limpia();if(cambio){cambio=0;const v=structuredClone(vivos);oyen.forEach(f=>f(v))}return c&&t};
  p.inicio();fin();
  const sale=(q,d)=>(turno=turno.then(()=>{pend=0;
    const f=p['s:'+q.split('/').pop()];if(!f)return{ok:false,t:'{"error":"No existe."}'};
    let t='null',mal;
    try{t=txt(Number(f(m.de_json(mete(d)))&0xffffffffn))}catch(e){mal=String(e)}
    mal=fin()||mal;
    return mal?{ok:false,t:JSON.stringify({error:mal})}:{ok:true,t,s:pend};
  })).then(async r=>{
    // mientras un hilo trabaja, los demás pasan
    while(r.s){const[h,f,c]=r.s;h.r=await h.p;r=await(turno=turno.then(()=>{pend=0;tarde='null';let mal;try{p.t.get(f)(c)}catch(e){mal=String(e)}mal=fin()||mal;return mal?{ok:false,t:JSON.stringify({error:mal})}:{ok:true,t:tarde,s:pend}}))}
    return r
  });
  sale.cierra=()=>relojes.forEach(clearInterval);
  sale.oye=f=>{oyen.add(f);f(structuredClone(vivos));return()=>oyen.delete(f)};
  return sale;
}
