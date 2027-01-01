// Lienzo, teclas, dedo y GPU. Lo comparten la página en WASM y la exportada a JS.
function luxJuego(){
  const fin=new AbortController,op={signal:fin.signal},teclas=new Set,imgs={},dedo={_:'Dedo',x:0,y:0,toca:false},quieto=matchMedia('(prefers-reduced-motion:reduce)').matches;
  const N={ArrowUp:'arriba',ArrowDown:'abajo',ArrowLeft:'izquierda',ArrowRight:'derecha',' ':'espacio',Enter:'enter'},EN={up:'arriba',down:'abajo',left:'izquierda',right:'derecha',space:'espacio'};
  let lienzo,c,paso=0,limpio=false,gl2;
  const nombre=k=>N[k]||k.toLowerCase(),escribe=e=>/^(INPUT|TEXTAREA|SELECT|BUTTON)$/.test((e.composedPath()[0]||e.target).tagName);
  addEventListener('keydown',e=>{if(!lienzo||escribe(e)||e.ctrlKey||e.metaKey||e.altKey)return;teclas.add(nombre(e.key));if(N[e.key])e.preventDefault()},op);
  addEventListener('keyup',e=>teclas.delete(nombre(e.key)),op);
  addEventListener('blur',()=>teclas.clear(),op);
  const programa=(gl,src)=>{
    const p=gl.createProgram();
    for(const[t,s]of[[gl.VERTEX_SHADER,'#version 300 es\nvoid main(){gl_Position=vec4(vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1),0,1);}'],[gl.FRAGMENT_SHADER,src]]){const h=gl.createShader(t);gl.shaderSource(h,s);gl.compileShader(h);if(!gl.getShaderParameter(h,gl.COMPILE_STATUS))throw Error('GPU: '+gl.getShaderInfoLog(h));gl.attachShader(p,h)}
    gl.linkProgram(p);gl.useProgram(p);return p
  };
  return{
    fin(){fin.abort()},
    lienzo(e,w,h){
      const d=Math.min(devicePixelRatio||1,2);e.lados=[w,h];e.width=w*d;e.height=h*d;e.style.aspectRatio=w+'/'+h;e.style.width='min(100%,'+w+'px)';
      if(e.gpu)return;
      lienzo=e;e.escala=d;e.replaceChildren=()=>{c=e.getContext('2d');c.setTransform(1,0,0,1,0,0);c.clearRect(0,0,e.width,e.height);c.setTransform(d,0,0,d,0,0)};
      const mira=v=>{const r=e.getBoundingClientRect();dedo.x=(v.clientX-r.left)*w/r.width;dedo.y=(v.clientY-r.top)*h/r.height};
      e.addEventListener('pointerdown',v=>{mira(v);dedo.toca=true;e.setPointerCapture(v.pointerId)},op);
      e.addEventListener('pointermove',mira,op);
      for(const q of['pointerup','pointercancel'])e.addEventListener(q,()=>{dedo.toca=false},op)
    },
    // [qué, x, y, a, b, color, texto o imagen]
    dibuja([q,x,y,a,b,color,t]){
      if(!lienzo)return;
      if(!c||c.canvas!==lienzo)c=lienzo.getContext('2d');
      if(!limpio){limpio=true;c.setTransform(lienzo.escala,0,0,lienzo.escala,0,0);c.clearRect(0,0,...lienzo.lados)}
      c.fillStyle=c.strokeStyle=color||getComputedStyle(lienzo).color;
      if(q=='circulo'){c.beginPath();c.arc(x,y,Math.max(a,0),0,7);c.fill()}
      else if(q=='rect')c.fillRect(x,y,a,b);
      else if(q=='linea'){c.lineWidth=t||3;c.lineCap='round';c.beginPath();c.moveTo(x,y);c.lineTo(a,b);c.stroke()}
      else if(q=='letras'){c.font='600 '+(a||20)+'px '+getComputedStyle(lienzo).fontFamily;c.textAlign='center';c.textBaseline='middle';c.fillText(t,x,y)}
      else if(q=='foto'){const i=imgs[t]??=Object.assign(new Image,{src:t});if(i.complete&&i.naturalWidth)c.drawImage(i,x,y,a,b)}
    },
    /** Lo dibujado: recortado, centrado y junto en n por n cuadros, de 0 a 1. Igual que hace ai2train con un .png. */
    trazo(n){
      const r=Array(n*n).fill(0);if(!lienzo||!(n>0&&n<65))return r;
      const w=lienzo.width,h=lienzo.height,t=lienzo.getContext('2d').getImageData(0,0,w,h).data,F=Math.floor;let a=w,b=h,z=0,d=0;
      for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(t[(y*w+x)*4+3]>40){if(x<a)a=x;if(y<b)b=y;if(x>=z)z=x+1;if(y>=d)d=y+1}
      if(!z)return r;
      const l=Math.max(z-a,d-b)/n,ox=(a+z)/2-l*n/2,oy=(b+d)/2-l*n/2;
      return r.map((_,i)=>{let s=0;for(let k=0;k<36;k++){const x=F(ox+l*(i%n+k%6/6+1/12)),y=F(oy+l*(F(i/n)+F(k/6)/6+1/12));if(x>=0&&y>=0&&x<w&&y<h)s+=t[(y*w+x)*4+3]/255}return F(s/36*100+.5)/100})
    },
    tecla:n=>teclas.has(EN[n]||String(n).toLowerCase()),
    dedo:()=>({...dedo}),paso:()=>paso,
    cuadro(f){
      let antes=performance.now();
      const otro=async t=>{if(fin.signal.aborted)return;paso=Math.min(Math.max(t-antes,0)/1000,.1);antes=t;limpio=false;await f();requestAnimationFrame(otro)};
      requestAnimationFrame(otro)
    },
    /** Pinta cada punto con el programa que el compilador escribió para la GPU. */
    pinta(e,src){
      const gl=e.getContext('webgl2');e.gpu={};
      if(!gl){e.title='Este navegador no tiene GPU disponible.';return}
      const p=programa(gl,src),u=n=>gl.getUniformLocation(p,n),ini=performance.now();
      const otro=()=>{
        if(fin.signal.aborted)return;
        gl.viewport(0,0,e.width,e.height);gl.uniform2f(u('lados'),e.width,e.height);gl.uniform1f(u('v_tiempo'),quieto?0:(performance.now()-ini)/1000);
        for(const n in e.gpu)gl.uniform1f(u(n),e.gpu[n]);
        gl.drawArrays(gl.TRIANGLES,0,3);setTimeout(()=>requestAnimationFrame(otro),quieto?200:0)
      };otro()
    },
    dato(e,n,v){if(e.gpu)e.gpu[n]=Number(v)||0},
    /** La misma cuenta para toda la lista. Da null si aquí no se puede, y entonces la hace el procesador. */
    cuenta(src,lista,datos){
      try{
        const gl=gl2??=new OffscreenCanvas(1,1).getContext('webgl2');
        if(!gl||!gl.getExtension('EXT_color_buffer_float')||!lista.length||!lista.every(x=>typeof x=='number'))return null;
        const w=Math.min(lista.length,2048),h=Math.ceil(lista.length/w);if(h>2048)return null;
        const p=programa(gl,src),d=new Float32Array(w*h*4);lista.forEach((x,i)=>{d[i*4]=x});
        const tex=(x)=>{const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,w,h,0,gl.RGBA,gl.FLOAT,x);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);return t};
        const sale=tex(null),entra=tex(d),fb=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,sale,0);
        if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)return null;
        gl.viewport(0,0,w,h);gl.uniform1i(gl.getUniformLocation(p,'entra'),0);for(const n in datos)gl.uniform1f(gl.getUniformLocation(p,n),datos[n]);
        gl.drawArrays(gl.TRIANGLES,0,3);const r=new Float32Array(w*h*4);gl.readPixels(0,0,w,h,gl.RGBA,gl.FLOAT,r);
        for(const t of[sale,entra])gl.deleteTexture(t);gl.deleteFramebuffer(fb);gl.deleteProgram(p);
        const v=lista.map((_,i)=>+r[i*4].toPrecision(7));return v.every(Number.isFinite)?v:null
      }catch(e){console.warn(e);return null}
    }
  }
}
