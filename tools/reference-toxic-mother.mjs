import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const root=resolve(dirname(fileURLToPath(import.meta.url)),"..");
// Execute the recovered class and SWF frame scripts in the same display-list
// interpreter used for Bigfoot; none of the Mother state logic is rewritten.
let program=readFileSync(join(root,"tools","reference-toxic-boss.mjs"),"utf8");
program=program.slice(0,program.indexOf("const sourceFile = "));
program=program.replace(/const root = .*?;/,`const root = ${JSON.stringify(root)};`).replace("constructor(id = 638","constructor(id = 840");
program=program.replace("context.play = () => this.play();", "context.play = () => this.play(); context.gotoAndPlay = frame => this.gotoAndPlay(frame);");
program+=String.raw`
Clip.prototype.gotoAndPlay=function(frame){
 this.gotoAndStop(frame);this.play();
};
context=vm.createContext({
 MovieClip:Clip,random:()=>0,
 com:{nitrome:{toxic:{Global:{BOMB_BOSS:5}}}},
 flash:{geom:{ColorTransform:class{}}}
});
const code=source(join(scripts,"__Packages","com","nitrome","toxic","FinalBoss.as"))
 .replace("class com.nitrome.toxic.FinalBoss extends MovieClip","class FinalBoss extends MovieClip")
 .replace(/^   var \w+;\r?$/gm,"").replace(/^   var /gm,"   ")
 .replace("function FinalBoss()","constructor()").replace(/^   function /gm,"   ");
const events=[];
const trig=JSON.parse(readFileSync(join(root,"rust","assets","toxic2","laser-trig.json")));
context.com.nitrome.toxic.Global.level_width=2200;
context.com.nitrome.toxic.Global.level_height=800;
context.com.nitrome.toxic.TrigLookup={cos_data:trig.map(t=>t[0]),sin_data:trig.map(t=>t[1])};
const laserCode=source(join(scripts,"__Packages","com","nitrome","toxic","BossLaser.as"))
 .replace("class com.nitrome.toxic.BossLaser extends MovieClip","class BossLaser extends MovieClip")
 .replace(/^   var \w+;\r?$/gm,"").replace(/^   var /gm,"   ")
 .replace("function BossLaser()","constructor()").replace(/^   function /gm,"   ")
 .replaceAll("var _loc","var _loc");
context._root={
 cutscene:{gotoAndPlay(label){events.push(["cutscene",label]);}},
 boss_health_panel:{displayHealth(){},setActive(){}},
 game:{bossbmp_holder:{transform:{colorTransform:{}}},grow_holder:{},safe_holder:{}}
};
vm.runInContext(code+"\nglobalThis.Boss=FinalBoss;",context);
vm.runInContext(laserCode+"\nglobalThis.Laser=BossLaser;",context);
const laser=new context.Laser();
laser._x=880;laser._y=523;
laser.init({getLaserSceneryCollision:(_x,y)=>y>=672,getRobotCollision:()=>false,getBombCollision:()=>false});
laser.drawing_clip={clear(){},lineStyle(){},moveTo(){},lineTo(){}};
laser.spark_clip={};
const grow=new Clip(842);
context._root.game.grow_holder.boss2=grow;
const boss=new context.Boss();
context._root.game.safe_holder.boss2=boss;
boss._x=880;boss._y=672;
const player={_x:800,_y:672,paused:false,
 quickPause(){this.paused=true;},finishQuickPause(){this.paused=false;},forcedGameOver(){}};
grow.hitTest=()=>false;
context._root.game.grow_holder.hitTest=()=>false;
boss.init({
 nextDoor:s=>events.push(["close",s]),openDoor:s=>events.push(["open",s]),
 adjustScroll:s=>events.push(["camera",s]),smoothScroll:()=>events.push(["release"]),
 smoothScrollBoss(){},startScreenShake:()=>events.push(["shake"]),
 drawBossBody:()=>events.push(["cover"]),fireMissile:(x,y,d)=>events.push(["missile",d]),
 createExplosion:()=>events.push(["explosion"])
},laser,
 ...Array.from({length:4},()=>({startDrop(){events.push(["debris"]);}})));
boss.setPlayer(player);
const frames=[];
let attackTicks=0;
const seen=new Set();
for(let frame=0;frame<7000&&!boss.finish_die;frame++){
 events.length=0;
 const eligible=boss.collect(), growing=grow.collect();
 boss.main();
 laser.main();
 boss.advance(eligible);grow.advance(growing);
 seen.add(boss.stage+"/"+boss.state);
 if(boss.state===boss.WAIT)attackTicks++;else attackTicks=0;
 const ready=boss.stage===1?seen.has("1/6"):boss.stage<4?seen.has(boss.stage+"/5"):seen.has(boss.stage+"/7");
 const contact=ready&&boss.state===boss.WAIT&&!boss.hit&&attackTicks>=3;
 if(contact)boss.doHit();
 frames.push({state:boss.state,stage:boss.stage,hits:boss.hits,hit:boss.hit,
 hit_count:boss.hit_count,hit_record:boss.hit_record,wait:boss.wait_count,
 paused:player.paused,finished:boss.finish_die,contact,
 laser:{active:laser.active,age:laser.laser_count,degrees:laser.deg??180,
  end:Number.isFinite(laser.spark_clip._x)?[880+laser.spark_clip._x,523+laser.spark_clip._y]:null},
 events:[...events]});
}
if(!boss.finish_die||boss.hits!==0)throw Error("Mother reference did not finish");
function actor(name){
 const code=source(join(scripts,"__Packages","com","nitrome","toxic",name+".as"))
  .replace("class com.nitrome.toxic."+name+" extends MovieClip","class "+name+" extends MovieClip")
  .replace(/^   var \w+;\r?$/gm,"").replace(/^   var /gm,"   ")
  .replace("function "+name+"()","constructor()").replace(/^   function /gm,"   ");
 vm.runInContext(code+"\nglobalThis.Actor="+name+";",context);
 return context.Actor;
}
const Missile=actor("BossMissile"),missiles=[];
for(const direction of [0,45,90,135,180,225,270,315]){
 const missile=new Missile();missile._x=880;missile._y=523;
 missile.init({removeMissile(){}},direction);
 const frames=[];
 for(let i=0;i<80;i++){missile.main();frames.push([missile._x,missile._y,!!missile.removed]);if(missile.removed)break;}
 missiles.push({direction,frames});
}
const Debris=actor("BossDebris"),debris=new Debris();
debris.startDrop();
const debrisFrames=[];
while(debris.active){debris.main();debrisFrames.push([debris._y,debris.rot,debris.active]);}
writeFileSync(join(root,"rust","toxic2","tests","fixtures","mother-actionscript.json"),
 JSON.stringify({provenance,frames,missiles,debris:debrisFrames})+"\n");
console.log("Mother AS2 reference: "+frames.length+" ticks, all five phases and exit.");
`;
try { await import(`data:text/javascript;base64,${Buffer.from(program).toString("base64")}`); }
catch(error){console.error(error.message);process.exitCode=1;}
