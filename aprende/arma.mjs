// Junta las lecciones y las animaciones en web/aprende/
import fs from 'fs';
const d=new URL('.',import.meta.url).pathname,s=d+'../web/aprende/';
fs.mkdirSync(s,{recursive:true});
const A=Object.fromEntries(fs.readdirSync(d).filter(f=>f.endsWith('.lux')).map(f=>[f.slice(0,-4),fs.readFileSync(d+f,'utf8')]));
const L=fs.readFileSync(d+'lecciones.mjs','utf8').replace('export default','const LECCIONES=');
fs.writeFileSync(s+'lecciones.js','const ANIMACIONES='+JSON.stringify(A)+';\n'+L);
fs.copyFileSync(d+'pagina.html',s+'index.html');
fs.copyFileSync(d+'../web/motor.js',s+'motor.js');
