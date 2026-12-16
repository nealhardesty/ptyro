(function(){
'use strict';
var root=document.documentElement;
var mq=window.matchMedia('(prefers-reduced-motion: reduce)');
var reduced=mq.matches; if(reduced)root.classList.add('rm');
mq.addEventListener&&mq.addEventListener('change',function(e){reduced=e.matches;root.classList.toggle('rm',reduced);if(!reduced)start();else draw(0)});
var hidden=false;
document.addEventListener('visibilitychange',function(){hidden=document.hidden;root.classList.toggle('paused',hidden);if(!hidden)start()});

/* ---------- hero ---------- */
var cv=document.getElementById('hub'),ctx=cv.getContext('2d'),tip=document.getElementById('tip'),list=document.getElementById('nodelist');
var C={pty:'#4da3ff',status:'#3ddc84',hook:'#ff7a45'};
var nodes=[
 {id:'claude',mono:'cl',col:'#ff7a45',a:-1.9,d:'Claude Code in its own PTY and git worktree. Status arrives from its hooks (PermissionRequest, Stop, ...), relayed by ptyro hook. No screen scraping.'},
 {id:'codex',mono:'cx',col:'#3ddc84',a:-0.5,d:'Codex, same shape: its own PTY, its own worktree, its own hook events. A permission prompt becomes status, then a key press away.'},
 {id:'antigravity',mono:'ag',col:'#4da3ff',a:0.8,d:'Antigravity (agy). Runs beside the others with its status and permission prompts you can answer from anywhere.'},
 {id:'opencode',mono:'oc',col:'#b57bff',a:2.0,d:'OpenCode. Its status comes over its own event stream, which the daemon listens to.'},
 {id:'shells',mono:'sh',col:'#ffd23f',a:3.3,d:'Plain shells, numbered tmux-style (Alt-1..9). Same daemon, same emulator, same detach and reattach.'}
];
nodes.forEach(function(n){n.ox=0;n.oy=0;n.tx=0;n.ty=0;n.x=0;n.y=0;n.pk=[]});
var W=0,H=0,dpr=1,hub={x:0,y:0},R=0,t0=performance.now(),last=t0,over=null,drag=null,raf=0,time=0,reach=0;
function size(){
 var r=cv.getBoundingClientRect();dpr=Math.min(window.devicePixelRatio||1,2);W=r.width;H=r.height;
 cv.width=W*dpr;cv.height=H*dpr;ctx.setTransform(dpr,0,0,dpr,0,0);
 var wide=W>900,cp=cv.parentNode.querySelector('.copy'),tr=0;
 if(wide&&cp){var cr=cp.getBoundingClientRect(),pr=parseFloat(getComputedStyle(cp).paddingRight)||0;tr=Math.max(cr.right-cv.getBoundingClientRect().left-pr,0)+36}
 hub.x=wide?tr+(W-tr)/2:W/2;hub.y=wide?H*0.5:H*0.76;
 R=wide?Math.max(70,Math.min(H*0.4,((W-tr)/2-48)/1.15)):Math.min(W*0.34,H*0.14);
}
function pos(n){
 var a=n.a+time*0.05;
 n.bx=hub.x+Math.cos(a)*R*1.15;n.by=hub.y+Math.sin(a)*R*0.82;
 n.x=n.bx+n.ox;n.y=n.by+n.oy;
}
function rr(x,y,w,h,r){ctx.beginPath();ctx.moveTo(x+r,y);ctx.arcTo(x+w,y,x+w,y+h,r);ctx.arcTo(x+w,y+h,x,y+h,r);ctx.arcTo(x,y+h,x,y,r);ctx.arcTo(x,y,x+w,y,r);ctx.closePath()}
function spawn(){
 var n=nodes[Math.floor(Math.random()*nodes.length)];
 var k=['pty','pty','status','hook'][Math.floor(Math.random()*4)];
 n.pk.push({k:k,t:0,dir:k==='pty'?(Math.random()<.5?1:-1):1,sp:.35+Math.random()*.35});
}
function draw(dt){
 ctx.clearRect(0,0,W,H);
 nodes.forEach(pos);
 // spokes
 nodes.forEach(function(n){
  var g=ctx.createLinearGradient(hub.x,hub.y,n.x,n.y);g.addColorStop(0,'rgba(255,255,255,.05)');g.addColorStop(1,n.col+'88');
  ctx.strokeStyle=g;ctx.lineWidth=over===n?2:1.2;ctx.beginPath();ctx.moveTo(hub.x,hub.y);ctx.lineTo(n.x,n.y);ctx.stroke();
 });
 // orbit ring
 ctx.strokeStyle='rgba(120,140,190,.12)';ctx.setLineDash([2,6]);ctx.beginPath();ctx.ellipse(hub.x,hub.y,R*1.15,R*.82,0,0,7);ctx.stroke();ctx.setLineDash([]);
 // packets
 nodes.forEach(function(n){
  for(var i=n.pk.length-1;i>=0;i--){var p=n.pk[i];if(dt)p.t+=dt*p.sp;if(p.t>=1){n.pk.splice(i,1);continue}
   var f=p.dir>0?p.t:1-p.t; // dir>0: node -> hub for hooks/status; pty both
   var fx=n.x+(hub.x-n.x)*f,fy=n.y+(hub.y-n.y)*f;
   ctx.fillStyle=C[p.k];ctx.shadowColor=C[p.k];ctx.shadowBlur=10;ctx.beginPath();
   if(p.k==='pty')ctx.rect(fx-3,fy-3,6,6);else ctx.arc(fx,fy,p.k==='hook'?4:3,0,7);
   ctx.fill();ctx.shadowBlur=0;
  }
 });
 // hub
 var pulse=reduced?0:Math.sin(time*1.6)*.5+.5;
 var hg=ctx.createRadialGradient(hub.x,hub.y,10,hub.x,hub.y,R*.9);hg.addColorStop(0,'rgba(255,138,31,'+(.22+.1*pulse)+')');hg.addColorStop(1,'rgba(255,138,31,0)');
 ctx.fillStyle=hg;ctx.beginPath();ctx.arc(hub.x,hub.y,R*.9,0,7);ctx.fill();
 var s=Math.max(64,Math.min(92,R*.42)),x=hub.x-s/2,y=hub.y-s/2;
 var fg=ctx.createLinearGradient(x,y,x+s,y+s);fg.addColorStop(0,'#ffd93b');fg.addColorStop(.5,'#ff8a1f');fg.addColorStop(1,'#f2331d');
 rr(x,y,s,s,s*.24);ctx.fillStyle='#0f1626';ctx.fill();ctx.lineWidth=3;ctx.strokeStyle=fg;ctx.stroke();
 ctx.fillStyle='#ffd23f';ctx.beginPath();ctx.arc(hub.x,y-s*.14,s*.05,0,7);ctx.fill();ctx.strokeStyle='#ffd23f';ctx.lineWidth=2;ctx.beginPath();ctx.moveTo(hub.x,y-s*.09);ctx.lineTo(hub.x,y);ctx.stroke();
 rr(x+s*.16,y+s*.26,s*.68,s*.42,s*.1);ctx.fillStyle='#05080f';ctx.fill();
 ctx.fillStyle='#3ddc84';ctx.beginPath();ctx.arc(hub.x-s*.14,hub.y-s*.02,s*.06,0,7);ctx.arc(hub.x+s*.14,hub.y-s*.02,s*.06,0,7);ctx.fill();
 ctx.fillStyle='#8e9bb4';ctx.font='11px ui-monospace,Menlo,monospace';ctx.textAlign='center';ctx.fillText('daemon',hub.x,y+s+18);
 // nodes
 nodes.forEach(function(n){
  var q=over===n||drag===n,ns=q?50:44;
  ctx.shadowColor=n.col;ctx.shadowBlur=q?26:12;rr(n.x-ns/2,n.y-ns/2,ns,ns,12);ctx.fillStyle='#121a2b';ctx.fill();ctx.shadowBlur=0;
  ctx.lineWidth=2;ctx.strokeStyle=n.col;ctx.stroke();
  ctx.fillStyle=n.col;ctx.font='700 15px ui-monospace,Menlo,monospace';ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillText(n.mono,n.x,n.y+1);
  ctx.textBaseline='alphabetic';ctx.fillStyle=q?'#fff':'#aab6cc';ctx.font='12px ui-monospace,Menlo,monospace';ctx.fillText(n.id,n.x,n.y+ns/2+16);
 });
}
function frame(now){
 raf=0;if(hidden||reduced||!visible)return;
 var dt=Math.min((now-last)/1000,.05);last=now;time+=dt;
 // springs
 nodes.forEach(function(n){if(drag!==n){n.ox*=Math.pow(.02,dt);n.oy*=Math.pow(.02,dt)}});
 if(Math.random()<dt*5&&nodes.reduce(function(a,n){return a+n.pk.length},0)<14)spawn();
 draw(dt);raf=requestAnimationFrame(frame);
}
function start(){if(reduced||hidden||!visible){draw(0);return}if(!raf){last=performance.now();raf=requestAnimationFrame(frame)}}
var visible=true;
if('IntersectionObserver' in window)new IntersectionObserver(function(e){visible=e[0].isIntersecting;if(visible)start()}).observe(cv);
function hit(px,py){for(var i=nodes.length-1;i>=0;i--){var n=nodes[i];if(Math.abs(px-n.x)<28&&Math.abs(py-n.y)<28)return n}return null}
function showTip(n){
 if(!n){tip.classList.remove('on');return}
 tip.innerHTML='<strong style="color:'+n.col+'">'+n.id+'</strong>'+n.d;
 var hr=cv.parentNode.getBoundingClientRect(),cr=cv.getBoundingClientRect();
 var x=Math.min(Math.max(n.x+34,8),W-290),y=Math.min(Math.max(n.y-20,70),H-150);
 tip.style.left=(x+cr.left-hr.left)+'px';tip.style.top=(y+cr.top-hr.top)+'px';tip.classList.add('on');
}
function pt(e){var r=cv.getBoundingClientRect();return[e.clientX-r.left,e.clientY-r.top]}
cv.addEventListener('pointermove',function(e){
 var p=pt(e);
 if(drag){var dx=p[0]-drag.bx,dy=p[1]-drag.by,m=Math.hypot(dx,dy),L=110;if(m>L){dx*=L/m;dy*=L/m}drag.ox=dx;drag.oy=dy;showTip(drag)}
 else{var n=hit(p[0],p[1]);if(n!==over){over=n;showTip(n);cv.style.cursor=n?'grab':''}}
 if(reduced)draw(0);
});
cv.addEventListener('pointerdown',function(e){var p=pt(e),n=hit(p[0],p[1]);if(n){drag=n;over=n;cv.setPointerCapture(e.pointerId);cv.classList.add('grab');showTip(n);if(reduced)draw(0)}});
function up(){drag=null;cv.classList.remove('grab');if(reduced){nodes.forEach(function(n){n.ox=n.oy=0});draw(0)}}
cv.addEventListener('pointerup',up);cv.addEventListener('pointercancel',up);
cv.addEventListener('pointerleave',function(){if(!drag){over=null;showTip(null);if(reduced)draw(0)}});
nodes.forEach(function(n){
 var b=document.createElement('button');b.type='button';b.textContent=n.id;b.style.borderLeft='3px solid '+n.col;
 function on(){over=n;showTip(n);if(reduced)draw(0)}function off(){over=null;showTip(null);if(reduced)draw(0)}
 b.addEventListener('focus',on);b.addEventListener('mouseenter',on);b.addEventListener('blur',off);b.addEventListener('mouseleave',off);list.appendChild(b);
});
window.addEventListener('resize',function(){size();if(reduced)draw(0)});
size();
if(reduced){nodes.forEach(function(n,i){n.pk.push({k:['pty','status','hook'][i%3],t:.35+.1*i,dir:1,sp:0})})}
start();

/* ---------- tour ---------- */
var tour=document.getElementById('tour'),steps=[].slice.call(document.querySelectorAll('.step')),nav=document.getElementById('stepnav'),dia=document.getElementById('dia'),prog=document.getElementById('prog');
var groups=[].slice.call(dia.querySelectorAll('.g')),cur=-1;
steps.forEach(function(s,i){var b=document.createElement('button');b.type='button';b.textContent=i+1;b.setAttribute('aria-label','Stage '+(i+1));b.addEventListener('click',function(){goto(i)});nav.appendChild(b)});
function goto(i){var top=tour.offsetTop,h=tour.offsetHeight-window.innerHeight;window.scrollTo({top:top+h*((i+.5)/steps.length),behavior:reduced?'auto':'smooth'})}
function setStep(i){
 if(i===cur)return;cur=i;
 steps.forEach(function(s,k){s.classList.toggle('on',k===i)});
 [].forEach.call(nav.children,function(b,k){if(k===i)b.setAttribute('aria-current','true');else b.removeAttribute('aria-current')});
 groups.forEach(function(g){var s=+g.dataset.s-1;g.classList.toggle('now',s===i);g.classList.toggle('past',s<i)});
}
function onScroll(){
 var y=window.scrollY,max=document.documentElement.scrollHeight-window.innerHeight;prog.style.width=(max>0?y/max*100:0)+'%';
 var r=tour.getBoundingClientRect(),h=r.height-window.innerHeight,p=Math.min(1,Math.max(0,-r.top/h));
 setStep(r.top>window.innerHeight*.5?-1+1:Math.min(steps.length-1,Math.floor(p*steps.length)));
}
window.addEventListener('scroll',onScroll,{passive:true});window.addEventListener('resize',onScroll);
onScroll();if(cur<0)setStep(0);

/* ---------- menu ---------- */
var mn=document.getElementById('menu');if(mn)mn.addEventListener('click',function(e){if(e.target.tagName==='A')mn.removeAttribute('open')});
/* ---------- copy ---------- */
[].forEach.call(document.querySelectorAll('[data-c]'),function(b){
 b.addEventListener('click',function(){
  var txt=document.getElementById(b.dataset.c).textContent;
  function ok(){b.textContent='Copied';b.classList.add('done');setTimeout(function(){b.textContent='Copy';b.classList.remove('done')},1600)}
  function fb(){var ta=document.createElement('textarea');ta.value=txt;ta.style.position='fixed';ta.style.opacity='0';document.body.appendChild(ta);ta.select();try{document.execCommand('copy');ok()}catch(e){}document.body.removeChild(ta)}
  if(navigator.clipboard&&window.isSecureContext)navigator.clipboard.writeText(txt).then(ok,fb);else fb();
 });
});
})();
/* ---------- lightbox ---------- */
(function(){
var lb=document.getElementById('lb'),li=document.getElementById('lbi'),lc=document.getElementById('lbc');
function open(src,cap){li.src=src;li.alt=cap;lc.textContent=cap+' | real ptyro 0.0.109 output; agents are scripted fakes';if(lb.showModal)lb.showModal();else lb.setAttribute('open','')}
document.addEventListener('click',function(e){var b=e.target.closest('[data-lb]');if(b){open(b.dataset.lb,b.dataset.cap||'');return}if(e.target===lb||e.target.id==='lbx')lb.close&&lb.close()});
})();
/* ---------- compare ---------- */
(function(){
var D=window.CMP;if(!D)return;
function el(t,c,h){var e=document.createElement(t);if(c)e.className=c;if(h!=null)e.innerHTML=h;return e}
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,function(c){return{'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]})}
document.getElementById('asof').textContent=D.asof;
document.getElementById('fair').textContent=D.fair_play_notes;
var P={};D.products.forEach(function(p){P[p.id]=p});
var short={aoe:'Agent of Empires',claude_squad:'claude-squad',claude_code:'Claude Code',diy:'tmux + scripts',t3code:'T3 Code'};
function nm(id){return short[id]||P[id].name}
var GL={yes:['&#10003;','yes'],partial:['&#9680;','partial'],no:['&#10007;','no'],unknown:['?','unknown (not found in docs read)']};
function glyph(v){var g=GL[v]||GL.unknown;return '<span class="g '+(GL[v]?v:'unknown')+'" role="img" aria-label="'+g[1]+'" title="'+g[1]+'">'+g[0]+'</span>'}
/* herdr vs ptyro */
var vs=document.getElementById('vs'),pt=P.ptyro,hd=P.herdr;
function card(p,c){var d=el('div','vs-card '+c);d.innerHTML='<h4>'+esc(p.name)+'</h4><p class="kd">'+esc(p.kind)+'</p><dl><dt>Licence</dt><dd>'+esc(p.licence)+'</dd><dt>Platforms</dt><dd>'+esc(p.platforms)+'</dd><dt>In short</dt><dd>'+esc(p.summary)+'</dd></dl>'+(p.id==='herdr'?'<dl><dt>Where herdr beats ptyro</dt></dl><ul>'+p.where_it_beats_ptyro.map(function(x){return'<li>'+esc(x)+'</li>'}).join('')+'</ul><dl><dt>Where ptyro beats herdr</dt></dl><ul>'+p.weaknesses_vs_ptyro.map(function(x){return'<li>'+esc(x)+'</li>'}).join('')+'</ul>':'<dl><dt>Strengths</dt></dl><ul>'+p.strengths.map(function(x){return'<li>'+esc(x)+'</li>'}).join('')+'</ul>');return d}
vs.appendChild(card(pt,'pt'));vs.appendChild(card(hd,'hd'));
/* matrix */
var cols=D.matrix.columns,rows=D.matrix.rows,groups=[],gsel={},mx=document.getElementById('mx'),q=document.getElementById('q'),gbox=document.getElementById('groups');
rows.forEach(function(r){if(groups.indexOf(r.group)<0)groups.push(r.group)});
function gb(label,key){var b=el('button',null,esc(label));b.type='button';b.setAttribute('aria-pressed','false');b.dataset.g=key;b.onclick=function(){if(key==='*'){gsel={}}else{if(gsel[key])delete gsel[key];else gsel[key]=1}render()};gbox.appendChild(b);return b}
gb('All','*');groups.forEach(function(g){gb(g,g)});
var open={};
function render(){
 var n=Object.keys(gsel).length,term=q.value.trim().toLowerCase();
 [].forEach.call(gbox.children,function(b){b.setAttribute('aria-pressed',b.dataset.g==='*'?String(n===0):String(!!gsel[b.dataset.g]))});
 var h='<thead><tr><th scope="col">Feature</th>'+cols.map(function(c,i){return'<th scope="col" class="'+(i<2?'hl':'')+'" title="'+esc(P[c].name)+'">'+esc(nm(c))+'</th>'}).join('')+'</tr></thead><tbody>';
 var last=null,cnt=0;
 rows.forEach(function(r,ri){
  if(n&&!gsel[r.group])return;if(term&&r.feature.toLowerCase().indexOf(term)<0&&r.group.toLowerCase().indexOf(term)<0)return;
  if(r.group!==last){h+='<tr class="grp"><td colspan="'+(cols.length+1)+'">'+esc(r.group)+'</td></tr>';last=r.group}
  cnt++;
  h+='<tr><th scope="row"><button type="button" class="rowb" data-r="'+ri+'" aria-expanded="'+(!!open[ri])+'">'+esc(r.feature)+'</button></th>'+cols.map(function(c,i){return'<td class="'+(i<2?'hl':'')+'">'+glyph(r.cells[c])+'</td>'}).join('')+'</tr>';
  if(open[ri]){var d=r.detail||{};h+='<tr class="det"><td colspan="'+(cols.length+1)+'"><div>'+(r.note?'<span><b>Note:</b> '+esc(r.note)+'</span>':'')+Object.keys(d).map(function(k){return'<span><b>'+esc(nm(k))+':</b> '+esc(d[k])+'</span>'}).join('')+'</div></td></tr>'}
 });
 if(!cnt)h+='<tr><td colspan="'+(cols.length+1)+'">No feature matches.</td></tr>';
 mx.innerHTML=h+'</tbody>';
}
mx.addEventListener('click',function(e){var b=e.target.closest('.rowb');if(!b)return;var i=b.dataset.r;open[i]=!open[i];render();var nb=mx.querySelector('[data-r="'+i+'"]');nb&&nb.focus()});
q.addEventListener('input',render);render();
/* shines / others / gaps */
document.getElementById('shines').innerHTML=D.shines.map(function(s){return'<div class="item"><b>'+esc(s.claim)+'</b><span class="cav">Caveat: '+esc(s.caveat)+'</span></div>'}).join('');
document.getElementById('others').innerHTML=D.products.filter(function(p){return p.id!=='ptyro'&&p.where_it_beats_ptyro&&p.where_it_beats_ptyro.length}).map(function(p){return'<div class="item"><b>'+esc(p.name)+'</b><ul>'+p.where_it_beats_ptyro.map(function(x){return'<li>'+esc(x)+'</li>'}).join('')+'</ul></div>'}).join('');
document.getElementById('gaps').innerHTML=D.honest_gaps.map(function(x){return'<li>'+esc(x)+'</li>'}).join('');
document.getElementById('srcs').innerHTML=D.products.map(function(p){return'<p><b>'+esc(p.name)+'</b>: '+p.sources.map(function(s){return'<a href="'+esc(s.url)+'" rel="noopener">'+esc(s.url.replace(/^https?:\/\//,''))+'</a> ['+esc(s.confidence)+' '+esc(s.date)+']'}).join(', ')+'</p>'}).join('');
})();
