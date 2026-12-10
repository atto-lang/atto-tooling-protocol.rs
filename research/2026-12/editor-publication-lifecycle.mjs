// Companion to the tooling protocol semantic-query-revision model.
// MODEL_ONLY: serialized lifecycle, not a production or compiler proof.
import assert from 'node:assert/strict';
import test from 'node:test';

export function runPublicationModel() {
  const MAX = 2;
  const same = (a, b) => a !== null && b !== null && a.every((v, i) => v === b[i]);
  const ids = [];
  for (let e = 0; e <= MAX; e++) for (let r = 0; r <= MAX; r++) for (let t = 0; t <= MAX; t++) ids.push([e, r, t]);
  const events = [{kind:'edit'}, {kind:'refresh'}, {kind:'switch'}, {kind:'unknown'}, ...ids.map(id => ({kind:'complete',id})), {kind:'complete',id:[-1,0,0]}, {kind:'complete',id:[MAX+1,0,0]}];
  // Independent oracle stores explicit immutable pending and publication identities.
  function oracle(s,event) {
    const {current,pending}=s;
    const [e,r,t]=current;
    switch(event.kind){
      case 'edit': return r===MAX?s:{current:[e,r+1,t],pending:null,publication:null};
      case 'refresh': {if(t===MAX)return s;const next=[e,r,t+1];return {current:next,pending:next,publication:null};}
      case 'switch': return e===MAX?s:{current:[e+1,0,0],pending:null,publication:null};
      case 'complete': return same(pending,event.id)?{current,pending:null,publication:event.id}:s;
      default:return s;
    }
  }
  // Counter/flag representation follows the abstract SMT model.
  function step(s,event,mutant='none') {
    let {e,r,t,p,v}=s;
    switch(event.kind){
      case 'edit':
        if(r===MAX&&mutant!=='wrap')return s;
        r=(r+1)%(MAX+1);p=false;if(mutant!=='keep-visible')v=false;break;
      case 'refresh':
        if(t===MAX)return s;
        t++;p=true;v=false;break;
      case 'switch':
        if(e===MAX)return s;
        e++;r=0;t=0;p=false;v=false;break;
      case 'complete':
        if((!p&&mutant!=='omit-pending')||
           (event.id[0]!==e&&mutant!=='omit-epoch')||
           (event.id[1]!==r&&mutant!=='omit-revision')||
           (event.id[2]!==t&&mutant!=='omit-ticket'))return s;
        p=false;v=true;break;
      default:return s;
    }
    return {e,r,t,p,v};
  }
  const normalize=s=>({e:s.current[0],r:s.current[1],t:s.current[2],p:s.pending!==null,v:s.publication!==null});
  const start={current:[0,0,0],pending:null,publication:null};
  const key=s=>JSON.stringify(s);
  const seen=new Set([key(start)]),queue=[start];
  const mutations=Object.fromEntries(['wrap','keep-visible','omit-pending','omit-epoch','omit-revision','omit-ticket'].map(m=>[m,0]));
  let transitions=0;
  for(let i=0;i<queue.length;i++){
    const s=queue[i];
    for(const event of events){
      const next=oracle(s,event),expected=normalize(next);
      assert.deepEqual(step(normalize(s),event),expected);
      assert.ok(!(next.pending&&!same(next.pending,next.current)||next.publication&&!same(next.publication,next.current)||next.pending&&next.publication));
      for(const m of Object.keys(mutations))if(key(step(normalize(s),event,m))!==key(expected))mutations[m]++;
      transitions++;
      if(!seen.has(key(next))){seen.add(key(next));queue.push(next);}
    }
  }
  assert.ok(Object.values(mutations).every(n=>n>0));
  return {states:queue.length,transitions,mutations,scope:'bounded serialized lifecycle, counter max 2; no compiler, transport, authenticated identity or concurrent refinement'};
}
test('all reachable bounded editor publication states and defective guards',()=>{
  const result=runPublicationModel();
  assert.equal(result.states,57);
  assert.equal(result.transitions,1881);
  assert.deepEqual(result.mutations,{wrap:21,'keep-visible':12,'omit-pending':21,'omit-epoch':36,'omit-revision':36,'omit-ticket':36});
  console.log(JSON.stringify(result));
});
