// Bounded abstract token-count and UTF-8 budget admission. Not Rust execution.
function verifyTokenAdmission(){
 const words=["v1","1","actor","send","-","bad"],spaces=[" ","\t","\n","\r","\f"],isSpace=c=>spaces.includes(c);
 const bytes=s=>{let n=0;for(let c of s){let x=c.codePointAt(0);n+=x<128?1:x<2048?2:x<65536?3:4}return n};
 function bounded(s,limit=128){if(bytes(s)>limit)return {ok:false,reads:0};let i=0,fields=[];while(fields.length<7){while(i<s.length&&isSpace(s[i]))i++;if(i===s.length)break;const j=i;while(i<s.length&&!isSpace(s[i]))i++;fields.push(s.slice(j,i))}return {ok:fields.length===6&&fields[0]==="v1",reads:fields.length};}
 function reference(s,limit=128){if(bytes(s)>limit)return false;const f=s.split(/[ \t\n\r\f]+/).filter(Boolean);return f.length===6&&f[0]==="v1";}
 let cases=0,admitted=0,errors=0,maxReads=0,ignoreExtra=0,ignoreLimit=0;
 function test(s){const r=bounded(s),v=reference(s);cases++;admitted+=v;maxReads=Math.max(maxReads,r.reads);if(r.ok!==v)errors++;const f=s.split(/[ \t\n\r\f]+/).filter(Boolean);if((f.length>=6&&f[0]==="v1"&&bytes(s)<=128)!==v)ignoreExtra++;if((f.length===6&&f[0]==="v1")!==v)ignoreLimit++;}
 function walk(a,depth){test(a.join(spaces[a.length%5]));if(depth)for(let w of words)walk([...a,w],depth-1)}walk([],7);for(let n=0;n<160;n++)test("v1 1 1 actor send -"+" ".repeat(n));for(let n=1;n<100;n++)test("v1 1 1 "+"β".repeat(n)+" send -");test("v1 1 1 actor send -\v");
 if(errors||maxReads>7||!ignoreExtra||!ignoreLimit)throw Error("reference mismatch");return {cases,admitted,rejected:cases-admitted,errors,maxReads,ignoreExtra,ignoreLimit};
}
console.log(JSON.stringify(verifyTokenAdmission()));
