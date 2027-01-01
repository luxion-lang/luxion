// El puente fijo entre un programa de Luxion (WASM) y la página. Es igual para todos.
function luxion(raiz,motor,programa,op={}){
  const es=op.es!==false,CSS=['','','','backgroundColor','color','borderRadius','width','height','fontSize','margin','padding','textAlign','boxShadow','fontWeight','backgroundImage'],
    TAG=['h2','p','button','input','img','div','section','lux-fila','lux-rejilla','label','canvas'],EV=['click','input','change','mouseenter','keydown'],
    MAL=es?['','Aquí se esperaba un número.','No se puede dividir entre cero.','Aquí se esperaba una lista.','No se le puede añadir eso.','Esta repetición no termina nunca.','','No existe ese dato.','Las medidas de estas matrices no cuadran.']
      :['','A number was expected here.','Cannot divide by zero.','A list was expected here.','That cannot be added to it.','This loop never ends.','','There is no such field.','These matrix sizes do not match.'],
    H=[raiz],D=new TextDecoder,E=new TextEncoder,relojes=[],altos=[],cierra=[],ESPERA={};
  // Si un evento le habla al servidor, se pausa: se guarda la memoria, se espera, y se repite
  // desde el principio usando lo que ya se sabía (sabe). Nada se dibuja dos veces.
  let m,p,vivo=true,cola=Promise.resolve(),sabe=[],k=0,promesa,donde=[];
  const lee=(a,n)=>D.decode(new Uint8Array(m.memory.buffer,a,n)),
  txt=a=>lee(a+8,new DataView(m.memory.buffer).getUint32(a,true)),
  mete=s=>{const b=E.encode(s),a=m.pide(b.length);new Uint8Array(m.memory.buffer,a+8,b.length).set(b);return a},
  vez=f=>(...a)=>{if(k==sabe.length)sabe.push(f(...a));return sabe[k++]},
  dice=(t,c)=>{const e=document.createElement('p');e.className=c;e.textContent=t;if(c!='lux-dice')e.setAttribute('role','alert');raiz.append(e)},
  uno=async(f,a)=>{
    if(!vivo)return;
    for(const e of[...raiz.children])if(e.className=='lux-mal')e.remove();
    let t='',foto=op.remoto&&new Uint8Array(m.memory.buffer).slice();
    sabe=[];
    for(;;)try{
      k=0;donde=[];f(...a);p.pinta();
      const l=m.linea(),c=m.olvida();
      if(c)t=c==6?txt(Number(m.motivo()&0xffffffffn)):(es?'Error en la línea ':'Error on line ')+(l>1e6?l%1e6+(es?' de una librería':' of a library'):l)+': '+MAL[c];
      break
    }catch(e){
      if(e===ESPERA){const r=await promesa;if(!vivo)return;new Uint8Array(m.memory.buffer).set(foto);sabe.push(r);continue}
      t=e instanceof RangeError?(es?'Una función se llama a sí misma sin parar.':'A function calls itself forever.'):String(e);vivo=false;break
    }
    if(t)dice(t,'lux-mal');
    if(vivo)m.limpia();
    /*vivo*/baja();/*fin vivo*/
  },
  corre=(f,...a)=>cola=cola.then(()=>uno(f,a)),
  pide=op.pide||((q,d)=>fetch('_lux/'+q,{method:'POST',headers:{'Content-Type':'application/json'},body:d}).then(async r=>({ok:r.ok,t:await r.text()}))),
  llave=n=>'lux:'+(op.nombre||'')+':'+n;
  const fecha=s=>{const d=new Date,z=n=>String(n).padStart(2,'0'),v=[d.getDate()+'/'+(d.getMonth()+1)+'/'+d.getFullYear(),z(d.getHours())+':'+z(d.getMinutes()),d.getDate(),d.getMonth()+1,d.getFullYear(),d.getHours(),d.getMinutes(),d.getSeconds(),d.toLocaleDateString(s?'es':'en',{weekday:'long'}),d.getTime()],o={_:s?'Fecha':'Date'};
    (s?'fecha reloj dia mes año hora minuto segundo semana momento':'date clock day month year hour minute second weekday moment').split(' ').forEach((k,i)=>o[k]=v[i]);return JSON.stringify(o)};
  /*vivo*/// una caja que se desliza sigue abajo, salvo que la persona haya subido a leer
  const baja=()=>altos.forEach(e=>{if(!e.libre)e.scrollTop=1e9;e.alta=e.scrollHeight});raiz.addEventListener('load',baja,true);
  const oido=op.oido||((a,f)=>{const s=new EventSource('_lux-vivo/'+a);s.onmessage=e=>f(JSON.parse(e.data));return()=>s.close()});/*fin vivo*/
  /*suena*/let audio;const suena=s=>{
    // sonidos hechos al momento: [tono al inicio, tono al final, cuánto dura, forma]
    const v={pop:[[500,900,.08]],bien:[[660,660,.1],[880,880,.16]],mal:[[220,150,.28,'sawtooth']],moneda:[[988,988,.07,'square'],[1319,1319,.25,'square']],salto:[[260,720,.18,'square']],golpe:[[160,40,.16,'triangle']],toque:[[1200,1200,.03]]}[s]||
      {good:'bien',bad:'mal',coin:'moneda',jump:'salto',hit:'golpe',tap:'toque'}[s];
    if(typeof v=='string')return suena(v);
    if(!v){const a=new Audio(s);a.play().catch(()=>{});return}
    audio??=new AudioContext;audio.resume();let t=audio.currentTime;
    for(const[a,b,d,f]of v){const o=audio.createOscillator(),g=audio.createGain();o.type=f||'sine';o.frequency.setValueAtTime(a,t);o.frequency.exponentialRampToValueAtTime(b,t+d);g.gain.setValueAtTime(f?.07:.16,t);g.gain.exponentialRampToValueAtTime(.001,t+d);o.connect(g).connect(audio.destination);o.start(t);o.stop(t+d);t+=d}
  };/*fin suena*/
  /*foto*/const foto=e=>{
    const i=document.createElement('input');i.type='file';i.accept='image/*';e.lux='';e.append(i);
    i.onchange=async v=>{
      v.stopPropagation();const a=i.files[0];if(!a)return;
      try{
        // se achica antes de mandarla, y de paso pierde la ubicación y demás datos de la cámara
        const b=await createImageBitmap(a),k=Math.min(1,(op.remoto?1280:800)/Math.max(b.width,b.height)),c=document.createElement('canvas');
        c.width=b.width*k;c.height=b.height*k;c.getContext('2d').drawImage(b,0,0,c.width,c.height);
        if(op.remoto&&!op.pide){
          const r=await fetch('_lux-subir',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:await new Promise(r=>c.toBlob(r,'image/jpeg',.82))}),t=await r.json();
          if(!r.ok)throw Error(t.error);e.lux=t
        }else e.lux=c.toDataURL('image/jpeg',.75);
        e.dispatchEvent(new Event('change'))
      }catch(x){dice(x instanceof DOMException?(es?'Esa imagen no se pudo leer.':'That image could not be read.'):x.message,'lux-mal')}
      i.value=''
    }
  };/*fin foto*/
  /*juego*/const juego=luxJuego();cierra.push(juego.fin);/*fin juego*/
  /*mueve*/const mueve=(e,q,px,s)=>{
    const lado={derecha:[1,0],izquierda:[-1,0],arriba:[0,-1],abajo:[0,1]}[q],t=matchMedia('(prefers-reduced-motion:reduce)').matches?0:(+s||0)*1000;
    if(lado){const v=e.lux||[0,0],n=e.lux=v.map((x,i)=>x+lado[i]*(+px||80)),d=v=>`translate(${v[0]}px,${v[1]}px)`;e.style.transform=d(n);e.animate([{transform:d(v)},{transform:d(n)}],{duration:t,easing:'ease-out'});return}
    if(q=='aparecer')e.hidden=false;
    const a=e.animate({aparecer:{opacity:[0,1]},desaparecer:{opacity:[1,0]},girar:{rotate:['0deg','360deg']},temblar:{translate:['0','-8px','8px','-5px','5px','0']},latir:{scale:['1','1.12','1']}}[q],{duration:t,easing:'ease-out'});
    if(q=='desaparecer')a.onfinish=()=>{e.hidden=true};
  };/*fin mueve*/
  /*hilos*/const hilos=[];let prox;/*fin hilos*/
  const h={
    crea:vez((t,q)=>{const e=document.createElement(TAG[t]);/*foto*/if(t==9)foto(e);/*fin foto*/e.className='lux-'+TAG[t];(H[q||donde.at(-1)||0]||raiz).append(e);return H.push(e)-1}),
    pon:vez((i,q,a,n)=>{const e=q==15||q==17?raiz:i&&H[i];if(!e)return;const s=lee(a,n);
      if(q==15)e.style.cssText=s;/*suena*/else if(q==17)suena(s);/*fin suena*/else/*juego*/if(q>17)q==18?juego.lienzo(e,...s.split(' ').map(Number)):q==19?juego.pinta(e,s):juego.dato(e,...s.split(' '));else/*fin juego*/
      /*mueve*/if(q==16)mueve(e,...s.split(' '));else/*fin mueve*/
      if(CSS[q]){/*vivo*/if(q==7&&e.tagName=='DIV'){e.style.overflow='auto';altos.push(e);e.onscroll=()=>{if(e.scrollHeight==e.alta)e.libre=e.alta-e.scrollTop-e.clientHeight>40}}/*fin vivo*/e.style[CSS[q]]=q>4&&q<11&&/^[\d.]+$/.test(s)?s+'px':s;
        // que el texto se lea sobre cualquier fondo, si nadie eligió su color
        if(q==3&&!e.style.color){const[r,g,b]=(getComputedStyle(e).backgroundColor.match(/[\d.]+/g)||[255,255,255]).map(Number);e.style.color=r*.3+g*.59+b*.11<140?'#fff':'#16181d'}}
      else if(q==1){e.placeholder=s;e.setAttribute('aria-label',s);if(/clave|contrase|password/i.test(s))e.type='password'}else if(q==2)e.src=s;else if(e.tagName=='INPUT')e.value=s;
      else{const t=[...e.childNodes].find(x=>x.nodeType==3);t?t.data=s:e.prepend(s)}}),
    lee:i=>mete(h.lo(i)),
    lo:vez(i=>{const e=H[i];return i&&e?(e.lux!=null&&e.tagName=='LABEL'?e.lux:e.tagName=='INPUT'?e.value:e.textContent):''}),
    oye:vez((i,ev,f,c)=>{if(i&&H[i])H[i].addEventListener(EV[ev],e=>{if(ev!=4||e.key=='Enter'&&!e.isComposing&&e.target.tagName=='INPUT')corre(p.t.get(f),c)})}),
    ve:vez((i,q)=>{if(q==3)return void donde.push(i);if(q==4)return void donde.pop();const e=i&&H[i];if(e)q==2?e.replaceChildren():e.hidden=!q}),
    di:vez((q,a,n)=>dice(lee(a,n),q?'lux-aviso':'lux-dice')),
    cada:vez((ms,f,c)=>{/*hilos*/if(ms==-2){const h=hilos[prox];h.p.then(r=>{h.r=r;corre(p.t.get(f),c)});return}/*fin hilos*//*juego*/if(ms<0)return juego.cuadro(()=>corre(p.t.get(f),c));/*fin juego*/relojes.push(setInterval(()=>corre(p.t.get(f),c),ms))}),
    /*datos*/ir:vez(a=>{const u=txt(a);if(op.ir)op.ir(u);else if(!/^\s*(javascript|data):/i.test(u))location.href=u}),
    deja:vez((a,b)=>{try{localStorage.setItem(llave(txt(a)),txt(b))}catch{}}),
    trae:a=>{const s=h.tr(a);return s==null?0:mete(s)},
    tr:vez(a=>{try{return localStorage.getItem(llave(txt(a)))}catch{return null}}),
    llama(a,b){
      if(m.mal(0))return mete('null');
      if(k==sabe.length){promesa=pide(txt(a),txt(b)).catch(()=>({ok:false,t:JSON.stringify({error:es?'No se pudo hablar con el servidor.':'Could not reach the server.'})}));throw ESPERA}
      const r=sabe[k++];if(r.ok)return mete(r.t);
      let e;try{e=JSON.parse(r.t).error}catch{}
      m.lanza(0xFFF90000n<<32n|BigInt(mete(e||(es?'El servidor falló.':'The server failed.'))));return mete('null')
    },
    juega:()=>mete('null'),hila:()=>mete('null'),
    puente(a,b){const f=op.puente&&op.puente['lux_'+txt(a)];return mete(JSON.stringify(f?f(...JSON.parse(txt(b)).map(Number)):null))},
    mundo:q=>mete(h.mu(q)),mu:vez(q=>/*juego*/q==3?JSON.stringify(juego.dedo()):q==4?String(juego.paso()):/*fin juego*/q?fecha(q==1):String(Math.random())),
    /*juego*/juega:(q,a)=>mete(h.ju(q,a)),ju:vez((q,a)=>{
      const v=JSON.parse(txt(a));
      if(q==0)juego.dibuja(v);else if(q==1)return String(juego.tecla(v));
      else if(q==5)return JSON.stringify(juego.trazo(Number(v)));
      else if(q==2){const d={};for(let i=0;i<v[2].length;i+=2)d[v[2][i]]=v[2][i+1];return JSON.stringify(juego.cuenta(v[0],v[1],d))}
      else pide(v[0],JSON.stringify(v[1])).catch(()=>{});
      return 'null'}),/*fin juego*/
    /*hilos*/hila(q,a){const r=h.hl(q,a);if(r.e!=null){m.lanza(0xFFF90000n<<32n|BigInt(mete(r.e)));return mete('null')}return mete(r.t)},
    hl:vez((q,a)=>{
      const v=JSON.parse(txt(a));let t='null';
      if(q==6||q==7){const x=q==6?luxHila(motor,programa,v[0],JSON.stringify(v[1]),es,op.remoto&&!op.pide?new URL('_lux/',document.baseURI).href:'',MAL):{p:new Promise(r=>setTimeout(r,Math.max(+v[0]||0,0)*1000,{t:'null'}))};if(x.corta)cierra.push(x.corta);t=String(hilos.push(x)-1)}
      else if(q==9){if(!hilos[v[0]])return{e:es?'Aquí se esperaba un hilo.':'A thread was expected here.'};prox=v[0]}
      else if(q==8)return hilos[v[0]].r;
      return{t}}),/*fin hilos*/
    estado(){},cifra:()=>mete('null')/*fin datos*/
  };
  return WebAssembly.instantiate(motor,{}).then(r=>{m=r.instance.exports;return WebAssembly.instantiate(programa,{m,h})})
    .then(r=>{p=r.instance.exports;corre(p.inicio);
      /*vivo*/const ms={};for(const k in p)if(k.startsWith('x:')){const[a,b]=k.slice(2).split('/');(ms[a]??=[]).push(b)}
      for(const a in ms)cierra.push(oido(a,o=>corre(()=>{for(const b of ms[a])if(b in o)p['x:'+a+'/'+b](mete(JSON.stringify(o[b])))})));/*fin vivo*/
      return()=>{vivo=false;cierra.forEach(f=>f());relojes.forEach(clearInterval)}}).catch(e=>dice(String(e),'lux-mal'));
}
