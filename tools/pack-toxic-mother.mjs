import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { decode, encode } from "./compose-toxic-atlas.mjs";
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),".."), work=path.resolve(process.argv[2]);
const name=process.argv[3]??"mother";
const out=path.join(root,"rust","assets","toxic2");
const jobs=JSON.parse(fs.readFileSync(path.join(work,"jobs.json"),"utf8"));
const dirs=format=>new Map(fs.readdirSync(path.join(work,format)).map(n=>[Number(n.match(/^DefineSprite_(\d+)/)?.[1]),n]));
const png=dirs("png"), svg=dirs("svg"), images=[], hashes=new Map(), frames=new Map();
let x=0,y=0,row=0;
const width=Number(process.argv[4]??4096);
const manifest={file:`${name}.png`,fps:30,source:"games/toxic2.swf",sha256:createHash("sha256").update(fs.readFileSync(path.join(root,"games","toxic2.swf"))).digest("hex"),frame_schema:["x","y","width","height","registration_x","registration_y"],animations:{}};
for(const job of jobs){
  const result=[];
  for(const id of job.ids){
    if(!frames.has(id)){
      const file=path.join(work,"png",png.get(id),"1.png");
      const vector=fs.readFileSync(path.join(work,"svg",svg.get(id),"1.svg"),"utf8");
      const m=vector.match(/<g transform="matrix\(([^)]+)\)"/)?.[1].split(",").map(Number);
      if(!m) throw Error(`Missing registration ${id}`);
      const element=vector.match(/<svg\b[^>]*>/)[0];
      const bounds=[
        Number(element.match(/\bwidth="([^"]+)px"/)[1]),
        Number(element.match(/\bheight="([^"]+)px"/)[1]),
      ];
      const hash=createHash("sha256").update(fs.readFileSync(file)).digest("hex");
      if(!hashes.has(hash)){
        const image=decode(file);
        if(x+image.width>width){x=0;y+=row+1;row=0;}
        hashes.set(hash,[x,y,image.width,image.height]);images.push({image,x,y});
        x+=image.width+1;row=Math.max(row,image.height);
      }
      const rect=hashes.get(hash);
      // FFDec's PNG includes glow padding that is absent from the SVG bounds.
      const origin=bounds.map((size,i)=>-m[4+i]-Math.floor((rect[2+i]-size)/2));
      frames.set(id,[...rect,...origin]);
    }
    result.push(frames.get(id));
  }
  manifest.animations[job.name]={frames:result};
  console.log(`Packed ${name}/${job.name}`);
}
let height=1;while(height<y+row)height*=2;
const atlas={width,height,pixels:Buffer.alloc(width*height*4)};
for(const {image,x,y} of images)for(let r=0;r<image.height;r++)image.pixels.copy(atlas.pixels,((y+r)*width+x)*4,r*image.width*4,(r+1)*image.width*4);
fs.writeFileSync(path.join(out,`${name}.png`),encode(atlas));
for(const [id,kind]of name==="mother"?[[1469,"cover"],[588,"solid"],[432,"hole"],[436,"border"]]:[]){
  const directory=path.join(work,"images");
  const file=fs.readdirSync(directory).find(n=>new RegExp(`^${id}(?:_|\\.)`).test(n));
  if(!file)throw Error(`Missing bitmap ${id}`);
  fs.copyFileSync(path.join(directory,file),path.join(out,`mother-${kind}.png`));
}
fs.writeFileSync(path.join(out,`${name}.json`),JSON.stringify(manifest)+"\n");
console.log(`${name}: ${jobs.length} animations, ${images.length} unique frames, ${width}x${height}`);
