// Research prototype; NOT normative or guest evidence.
// Type-Constrained Code Generation with Language Models (PLDI 2025), https://doi.org/10.1145/3729274
// atto-spec#457 owns compiler-guided completion and recovery obligations. This model checks stale-result rejection and type/ownership filtering only; no change to existing v1 correlated event protocol or compiler semantics.
// Run: node research/2026-12/semantic-query-revision.mjs
function test(){
 const assert=(v,m)=>{if(!v)throw Error(m)};
 function suggest(snapshot,query){
  if(query.revision!==snapshot.revision||query.unit!==snapshot.unit)return {kind:"stale"};
  if(!["read","take"].includes(query.operation))return {kind:"unsupported"};
  return {kind:"candidates",names:snapshot.facts.filter(f=>f.type===query.type&&f.state==="live"&&(query.operation==="read"||f.authority==="unique")).map(f=>f.name).sort()};
 }
 const types=["int","bool"],states=["live","moved"],auth=["unique","shared"];
 let cases=0;for(const t of types)for(const state of states)for(const authority of auth)for(const expected of types)for(const operation of ["read","take"])for(const revision of ["r1","r2"])for(const unit of ["u1","u2"]){
  const snap={unit:"u1",revision:"r1",facts:[{name:"x",type:t,state,authority}]};
  const got=suggest(snap,{unit,revision,type:expected,operation});
  if(unit!=="u1"||revision!=="r1")assert(got.kind==="stale","stale revision or unit");else assert(got.kind==="candidates"&&got.names.length===Number(t===expected&&state==="live"&&(operation==="read"||authority==="unique")),"filter");
  cases++;
 }
 return {cases,scope:"synthetic compiler facts; no trusted provenance, parser, actual completion or authority grant"};
}
console.log(JSON.stringify(test()));
