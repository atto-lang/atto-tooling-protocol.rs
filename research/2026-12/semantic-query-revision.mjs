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

// Companion to #4's experimental evidence admission. Exact identity fields are abstract values; no authenticated producer or concurrent store is modeled.
function auditPublicationBinding() {
    const fields=["source","compiler","configuration","artifact","manifest","backend","target","store","unit","epoch","request"];
    const a=Object.fromEntries(fields.map(k=>[k,1]));
    const fieldsEqual=(x,y,omit)=>fields.every(k=>k===omit||x[k]===y[k]);
    const admit=(active,response,complete,omit)=>!fieldsEqual(active,response,omit)?"stale":complete?"joinable":"unknown";
    let cases=0,accepted=0,unknown=0,stale=0;
    const omissionWitnesses=Object.fromEntries(fields.map(k=>[k,0]));
    for(let mask=0;mask<(1<<fields.length);mask++){
        const b=Object.fromEntries(fields.map((k,i)=>[k,1+((mask>>i)&1)]));
        for(const complete of [false,true]){
            const expected=mask===0?(complete?"joinable":"unknown"):"stale";
            const got=admit(a,b,complete);
            if(got!==expected)throw Error("identity oracle mismatch");
            cases++;
            if(got==="joinable")accepted++;
            else if(got==="unknown")unknown++;
            else stale++;
            if(complete&&mask!==0)for(const k of fields)if(admit(a,b,complete,k)==="joinable")omissionWitnesses[k]++;
        }
    }
    if(Object.values(omissionWitnesses).some(x=>x!==1))throw Error("omission mutation not uniquely detected");
    // Separate publication model: content can return to a previous revision (ABA).
    // Generation is scoped to a store lifetime; a new store cannot recycle old results.
    let aba=0,storeReuse=0;
    for(let request=1;request<=2;request++)for(let first=1;first<=2;first++){
        const original={...a,request,source:first};
        const middle={...original,source:3-first,epoch:2};
        const returned={...original,epoch:3};
        if(admit(middle,original,true)!=="stale"||admit(returned,original,true)!=="stale")throw Error("late result");
        if(admit(returned,original,true,"epoch")!=="joinable")throw Error("ABA mutant escaped");
        aba++;
        const replacement={...original,store:2};
        if(admit(replacement,original,true)!=="stale"||admit(replacement,original,true,"store")!=="joinable")throw Error("store reuse");
        storeReuse++;
    }
    return {cases,accepted,unknown,stale,omissionWitnesses,aba,storeReuse,scope:"finite identity equality and publication history; no authentication or actual concurrent store"};
}
console.log(JSON.stringify(auditPublicationBinding()));
