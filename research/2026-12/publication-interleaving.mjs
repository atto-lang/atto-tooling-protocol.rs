// Independent bounded host model: no authentication or concurrent Rust execution.
// Every use is a single atomic compare-and-publish transition in this model.
const events=['capture','advance','restore','restart','supersede','publish','partial'];
const same=(a,b,omit)=>['store','revision','epoch','request'].every(k=>k===omit||a[k]===b[k]);
function verify(omit){
 let traces=0,checks=0,accepted=0,violations=0;
 function walk(depth,active,ticket){
  if(depth===0){traces++;return;}
  for(const event of events){
   let next=active,held=ticket;
   if(event==='capture')held={...active};
   if(event==='advance')next={...active,revision:2,epoch:active.epoch+1};
   if(event==='restore')next={...active,revision:1,epoch:active.epoch+1};
   if(event==='restart')next={...active,store:active.store+1,epoch:1,request:1};
   if(event==='supersede')next={...active,request:active.request+1};
   if(event==='publish'||event==='partial'){
    checks++;
    const expected=!!held&&event==='publish'&&same(active,held);
    const got=!!held&&(event==='publish'||omit==='completeness')&&same(active,held,omit);
    if(got)accepted++;
    if(expected!==got)violations++;
   }
   walk(depth-1,next,held);
  }
 }
 walk(6,{store:1,revision:1,epoch:1,request:1},null);
 return {traces,checks,accepted,violations};
}
const good=verify();
const mutants=Object.fromEntries(['store','epoch','request','completeness'].map(k=>[k,verify(k)]));
if(!good.accepted||good.violations||Object.values(mutants).some(x=>!x.violations))throw Error('publication oracle failed');
console.log(JSON.stringify({good,mutants}));
