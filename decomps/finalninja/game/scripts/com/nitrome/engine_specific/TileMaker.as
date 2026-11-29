package com.nitrome.engine_specific
{
   import com.nitrome.engine.Clip;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Scroller;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.utils.getDefinitionByName;
   
   public class TileMaker
   {
      
      private static const UP:int = 1;
      
      private static const RIGHT:int = 2;
      
      private static const DOWN:int = 4;
      
      private static const LEFT:int = 8;
      
      private static const IN_PLAY:int = 2;
      
      private static const EMPTY:int = 1;
      
      public var class_names:Array;
      
      public var g:Game;
      
      private var i:int;
      
      public var s:Scroller;
      
      public var fixed:Boolean;
      
      public function TileMaker(param1:Game, param2:Scroller)
      {
         super();
         this.g = param1;
         this.s = param2;
         this.class_names = new Array("","InfoMC","BlockMC1","BlockMC2","BlockMC3","BlockMC4","BlockMC5","BlockMC6","BlockMC7","BlockMC8","BlockMC9","BlockMC10","BlockMC11","BlockMC12","BlockMC13","BlockMC14","BlockMC15","BlockMC16","BlockMC17","BlockMC18","BlockMC19","BlockMC20","BlockMC21","BlockMC22","BlockMC23","BlockMC24","BlockMC25","BlockMC26","BlockMC27","BlockMC28","BlockMC29","BlockMC30","BlockMC31","BlockMC32","BlockMC33","BlockMC34","BlockMC35","BlockMC36","BlockMC37","BlockMC38","BlockMC39","BlockMC40","BlockMC41","BlockMC42","BlockMC43","BlockMC44","BlockMC45","BlockMC46","BlockMC47","BlockMC48","BlockMC49","BlockMC50","BlockMC51","BlockMC52","BlockMC53","BlockMC54","BlockMC55","BlockMC56","BlockMC57","BlockMC58","BlockMC59","BlockMC60","BlockMC61","BlockMC62","BlockMC63","BlockMC64","BlockMC65","BlockMC66","BlockMC67","BlockMC68","BlockMC69","BlockMC70","BlockMC71","BlockMC72","BlockMC73","BlockMC74","BlockMC75","BlockMC76","BlockMC77","BlockMC78","BlockMC79","BlockMC80","BlockMC81"
         ,"BlockMC82","BlockMC83","BlockMC84","BlockMC85","BlockMC86","BlockMC87","BlockMC88","BlockMC89","BlockMC90","BlockMC91","BlockMC92","BlockMC93","BlockMC94","BlockMC95","BlockMC96","BlockMC97","BlockMC98","BlockMC99","BlockMC100","BlockMC101","BlockMC102","BlockMC103","BlockMC104","BlockMC105","","","","","","","","","","","BlockMC106","BlockMC107","BlockMC108","BlockMC109","BlockMC110","BlockMC111","BlockMC112","BlockMC113","BlockMC114","BackMC1","BackMC2","BackMC3","BackMC4","BackMC5","BackMC6","BackMC7","BackMC8","BackMC9","BackMC10","BackMC11","BackMC12","BackMC13","BackMC14","BackMC15","BackMC16","BackMC17","BackMC18","BackMC19","BackMC20","BackMC21","BackMC22","BackMC23","BackMC24","BackMC25","BackMC26","BackMC27","BackMC28","BackMC29","BackMC30","BackMC31","BackMC32","BackMC33","BackMC34","BackMC35","BackMC36","BackMC37","BackMC38","BackMC39","BackMC40","BackMC41","BackMC42","BackMC43","BackMC44","BackMC45","BackMC46","BackMC47","BackMC48","BackMC49","BackMC50","BackMC51","BackMC52"
         ,"BackMC53","BackMC54","BackMC55","BackMC56","BackMC57","BackMC58","BackMC59","BackMC60","BackMC61","BackMC62","BackMC63","BackMC64","BackMC65","BackMC66","BackMC67","BackMC68","BackMC69","BackMC70","BackMC71","BackMC72","BackMC73","BackMC74","BackMC75","BackMC76","BackMC77","BackMC78","BackMC79","BackMC80","BackMC81","BackMC82","BackMC83","SignMC1","SignMC2","SignMC3","SignMC4","SignMC5","SignMC6","SignMC7","SignMC8","SignMC9","SignMC10","SignMC11","SignMC12","SignMC13","SignMC14","SignMC15","SignMC16","SignMC17","SignMC18","SignMC19","SignMC20","SignMC21","SignMC22","SignMC23","SignMC24","SignMC25","SignMC26","SignMC27","SignMC28","SignMC29","SignMC30","SignMC31","SignMC32","SignMC33","SignMC34","SignMC35","SignMC36","SignMC37","SignMC38","SignMC39","SignMC40","SignMC41","SignMC42","SignMC43","SignMC44","SignMC45","SignMC46","SignMC47","SignMC48","SignMC49","SignMC50","SignMC51","SignMC52","SignMC53","SignMC54","SignMC55","SignMC56","SignMC57","SignMC58","SignMC59","SignMC60","SignMC61"
         ,"SignMC62","SignMC63","SignMC64","SignMC65","SignMC66","SignMC67","SignMC68","SignMC69","SignMC70","SignMC71","SignMC72","SignMC73","SignMC74","SignMC75","SignMC76","SignMC77","SignMC78","SignMC79","SignMC80","SignMC81","SignMC82","SignMC83","","","","","","","","","","","","","","","","","","","SignMC83","SignMC84","SignMC85","SignMC86","SignMC87","SignMC88","SignMC89","SignMC90","SignMC91","SignMC92","ScannerMC","DoorMC1","DoorMC2","GunBlockMC1","GunBlockMC2","GunBlockMC3","GunBlockMC4","LaserBlockMC1","LaserBlockMC2","LaserBlockMC3","LaserBlockMC4","BeamMC1","BeamMC2","BeamMC3","BeamMC4","SpiderMC","ElectricBlockMC1","ElectricBlockMC2","ElectricBlockMC3","ElectricBlockMC4","ElectricBlockMC5","ElectricBlockMC6","ElectricBlockMC7","ElectricBlockMC8","ElectricBlockMC9","ElectricBlockMC10","ScannerMC1","ScannerMC2","ScannerMC3","ScannerMC4","ScannerMC5","ScannerMC6","ScannerMC7","ScannerMC8","ForceFieldMC1","ForceFieldMC2","BeamMC1","BeamMC2","BeamMC3","BeamMC4","SpiderMC","DoorMC3","DoorMC4"
         ,"SpawnMC1","SpawnMC2","FlyingGunMC","FlyingGunMC","FlyingGunMC","FlyingGunMC","SpiderMC","SpiderMC","SniperMC","SpotMC1","SpotMC2","SpotMC3","CoinMC","HealthMC","GunManMC","GunManMC","BladeManMC","BladeManMC","BossMC","BossMC","ArrowMC1","ArrowMC2","ArrowMC3","ArrowMC4","BlockMC115","BlockMC116","BlockMC117","FinishMC","ScannerMC5","ScannerMC6","ScannerMC7","ScannerMC8","AchievementMC1","EasterEggMC","TriggerCoinMC","TargetCoinMC","flash.display.Sprite","flash.display.Sprite");
         this.i = 0;
         while(this.i < this.class_names.length)
         {
            if(this.class_names[this.i] != "")
            {
               this.class_names[this.i] = getDefinitionByName(this.class_names[this.i]) as Class;
            }
            ++this.i;
         }
      }
      
      public static function isBlock(param1:*) : Boolean
      {
         return isNaN(param1) && param1.block && !param1.force_field || isFinite(param1) && (param1 >= 2 && param1 <= 117 || param1 >= 321 && param1 <= 326 || param1 >= 327 && param1 <= 330 || param1 >= 336 && param1 <= 345 || param1 >= 361 && param1 <= 364 || param1 >= 387 && param1 <= 389);
      }
      
      public static function isSpawn(param1:*) : Boolean
      {
         return isNaN(param1) && Boolean(param1.spawn) || isFinite(param1) && (param1 == 363 || param1 == 364);
      }
      
      public static function isScanner(param1:int) : Boolean
      {
         return param1 >= 346 && param1 <= 353;
      }
      
      public static function isForceField(param1:*) : Boolean
      {
         return isNaN(param1) && Boolean(param1.force_field) || isFinite(param1) && param1 == 354;
      }
      
      public function mapElement(param1:int, param2:int) : Clip
      {
         var _loc4_:* = undefined;
         var _loc5_:Sprite = null;
         var _loc3_:int = param1 + param2 * this.s.width;
         this.fixed = true;
         if(this.s.map_array[param2][param1] >= 1)
         {
            _loc5_ = new this.class_names[this.s.map_array[param2][param1]]();
         }
         if(_loc5_ != null && !(this.s.map_array[param2][param1] == 363 || this.s.map_array[param2][param1] == 364) && !(this.s.map_array[param2][param1] >= 372 && this.s.map_array[param2][param1] <= 374) && !(this.s.map_array[param2][param1] >= 381 && this.s.map_array[param2][param1] <= 382))
         {
            _loc5_.x = param1 * this.s.scale;
            _loc5_.y = param2 * this.s.scale;
            this.s.tiles.addChild(_loc5_);
         }
         if(this.s.map_array[param2][param1] == 1)
         {
            this.i = 0;
            while(this.i < this.s.signage.length)
            {
               if(this.s.signage[this.i].n == _loc3_ && this.s.signage[this.i].layer == this.s.current_layer)
               {
                  _loc4_ = new Info(this.s.signage[this.i].text,_loc5_,this.g);
                  break;
               }
               ++this.i;
            }
         }
         else if(this.s.map_array[param2][param1] > 1 && this.s.map_array[param2][param1] <= 117 || this.s.map_array[param2][param1] >= 327 && this.s.map_array[param2][param1] <= 330 || this.s.map_array[param2][param1] >= 336 && this.s.map_array[param2][param1] <= 345 || this.s.map_array[param2][param1] >= 387 && this.s.map_array[param2][param1] <= 389)
         {
            if(this.s.map_array[param2][param1] >= 336 && this.s.map_array[param2][param1] <= 345)
            {
               _loc4_ = this.generateBlock("electric",_loc5_,param1,param2);
            }
            else
            {
               _loc4_ = this.generateBlock("static",_loc5_,param1,param2);
            }
         }
         else if(this.s.map_array[param2][param1] >= 320 && this.s.map_array[param2][param1] <= 382 || this.s.map_array[param2][param1] >= 390)
         {
            if(this.s.map_array[param2][param1] == 321 || this.s.map_array[param2][param1] == 322 || this.s.map_array[param2][param1] == 361 || this.s.map_array[param2][param1] == 362)
            {
               _loc4_ = this.generateBlock("field_door",_loc5_,param1,param2);
            }
            else if(this.s.map_array[param2][param1] >= 323 && this.s.map_array[param2][param1] <= 326)
            {
               _loc4_ = this.generateBlock("gun",_loc5_,param1,param2);
               if(this.s.map_array[param2][param1] == 323)
               {
                  _loc4_.setDirection(UP);
               }
               else if(this.s.map_array[param2][param1] == 324)
               {
                  _loc4_.setDirection(RIGHT);
               }
               else if(this.s.map_array[param2][param1] == 325)
               {
                  _loc4_.setDirection(DOWN);
               }
               else if(this.s.map_array[param2][param1] == 326)
               {
                  _loc4_.setDirection(LEFT);
               }
            }
            else if(this.s.map_array[param2][param1] >= 331 && this.s.map_array[param2][param1] <= 334 || this.s.map_array[param2][param1] >= 356 && this.s.map_array[param2][param1] <= 359)
            {
               this.synchro((_loc5_ as MovieClip).beam);
               if(this.s.map_array[param2][param1] <= 332)
               {
                  _loc4_ = new Laser(false,new Rect(_loc5_.x,_loc5_.y + 15,this.g.scale,this.g.scale - 30),_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] >= 356 && this.s.map_array[param2][param1] <= 357)
               {
                  _loc4_ = new Laser(true,new Rect(_loc5_.x,_loc5_.y + 15,this.g.scale,this.g.scale - 30),_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] >= 333 && this.s.map_array[param2][param1] <= 334)
               {
                  _loc4_ = new Laser(false,new Rect(_loc5_.x + 15,_loc5_.y,this.g.scale - 30,this.g.scale),_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] >= 358)
               {
                  _loc4_ = new Laser(true,new Rect(_loc5_.x + 15,_loc5_.y,this.g.scale - 30,this.g.scale),_loc5_ as MovieClip,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] == 335 || this.s.map_array[param2][param1] == 360 || this.s.map_array[param2][param1] == 369 || this.s.map_array[param2][param1] == 370)
            {
               _loc5_.x += 32;
               _loc5_.y += 32;
               if(this.s.map_array[param2][param1] == 335)
               {
                  _loc4_ = new Spider(Spider.DOWN,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 360)
               {
                  _loc4_ = new Spider(Spider.RIGHT,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 369)
               {
                  _loc4_ = new Spider(Spider.UP,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 370)
               {
                  _loc4_ = new Spider(Spider.LEFT,_loc5_ as MovieClip,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] >= 346 && this.s.map_array[param2][param1] <= 353 || this.s.map_array[param2][param1] >= 391 && this.s.map_array[param2][param1] <= 394)
            {
               if(this.s.map_array[param2][param1] == 346)
               {
                  _loc4_ = new TripWire(TripWire.FIXED,UP,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 347)
               {
                  _loc4_ = new TripWire(TripWire.FIXED,RIGHT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 348)
               {
                  _loc4_ = new TripWire(TripWire.FIXED,DOWN,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 349)
               {
                  _loc4_ = new TripWire(TripWire.FIXED,LEFT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 350)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,UP,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 351)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,RIGHT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 352)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,DOWN,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 353)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,LEFT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 391)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,UP,_loc5_,this.g);
                  _loc4_.other_way = true;
                  _loc4_.getCurrentAngle();
               }
               else if(this.s.map_array[param2][param1] == 392)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,RIGHT,_loc5_,this.g);
                  _loc4_.other_way = true;
                  _loc4_.getCurrentAngle();
               }
               else if(this.s.map_array[param2][param1] == 393)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,DOWN,_loc5_,this.g);
                  _loc4_.other_way = true;
                  _loc4_.getCurrentAngle();
               }
               else if(this.s.map_array[param2][param1] == 394)
               {
                  _loc4_ = new TripWire(TripWire.TURNING,LEFT,_loc5_,this.g);
                  _loc4_.other_way = true;
                  _loc4_.getCurrentAngle();
               }
            }
            else if(this.s.map_array[param2][param1] == 354 || this.s.map_array[param2][param1] == 355)
            {
               _loc4_ = new ForceField(_loc5_ as MovieClip,this.g);
               _loc4_.b = new Block(param1 * this.g.scale,param2 * this.g.scale,this.g.scale,this.g.scale);
               if(param2 > 0 && (isForceField(this.s.map_array[param2 - 1][param1]) || isForceField(this.s.map_array[param2 - 1][param1])) || param2 == 0)
               {
                  _loc4_.b.stack(UP);
               }
               if(param1 < this.s.width - 1 && (isForceField(this.s.map_array[param2][param1 + 1]) || isForceField(this.s.map_array[param2][param1 + 1])) || param1 == this.s.width - 1)
               {
                  _loc4_.b.stack(RIGHT);
               }
               if(param2 < this.s.height - 1 && (isForceField(this.s.map_array[param2 + 1][param1]) || isBlock(this.s.map_array[param2 + 1][param1])) || param2 == this.s.height - 1)
               {
                  _loc4_.b.stack(DOWN);
               }
               if(param1 > 0 && (isForceField(this.s.map_array[param2][param1 - 1]) || isBlock(this.s.map_array[param2][param1 - 1])) || param1 == 0)
               {
                  _loc4_.b.stack(LEFT);
               }
               _loc4_.b.force_field = true;
               if(this.g.alert_state == this.g.ACTIVE)
               {
                  _loc4_.b.active = true;
               }
               else if(this.g.alert_state == this.g.INACTIVE)
               {
                  _loc4_.b.active = false;
               }
               this.synchro((_loc5_ as MovieClip).field);
            }
            else if(this.s.map_array[param2][param1] == 363 || this.s.map_array[param2][param1] == 364)
            {
               _loc5_.x = param1 * this.s.scale;
               _loc5_.y = param2 * this.s.scale;
               this.g.spawn_holder.addChild(_loc5_);
               _loc4_ = this.generateBlock("spawn",_loc5_,param1,param2);
               if(this.s.map_array[param2][param1] == 363)
               {
                  _loc4_.backing = new SpawnBackMC1();
               }
               else if(this.s.map_array[param2][param1] == 364)
               {
                  _loc4_.backing = new SpawnBackMC2();
               }
               _loc4_.backing.x = _loc5_.x;
               _loc4_.backing.y = _loc5_.y;
               this.g.background_holder.addChild(_loc4_.backing);
               this.i = 0;
               while(this.i < this.g.spawnage.length)
               {
                  if(this.g.spawnage[this.i].x == param1 && this.g.spawnage[this.i].y == param2)
                  {
                     _loc4_.spawn_id = this.g.spawnage[this.i].id;
                     break;
                  }
                  ++this.i;
               }
            }
            else if(this.s.map_array[param2][param1] >= 365 && this.s.map_array[param2][param1] <= 368)
            {
               _loc5_.x += 32;
               _loc5_.y += 32;
               if(this.s.map_array[param2][param1] == 365)
               {
                  _loc4_ = new FlyingGun(FlyingGun.DOWN,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 366)
               {
                  _loc4_ = new FlyingGun(FlyingGun.RIGHT,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 367)
               {
                  _loc4_ = new FlyingGun(FlyingGun.UP,_loc5_ as MovieClip,this.g);
               }
               else if(this.s.map_array[param2][param1] == 368)
               {
                  _loc4_ = new FlyingGun(FlyingGun.LEFT,_loc5_ as MovieClip,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] == 371)
            {
               _loc4_ = new Sniper(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] >= 372 && this.s.map_array[param2][param1] <= 374)
            {
               _loc5_.x = param1 * this.s.scale;
               _loc5_.y = param2 * this.s.scale;
               this.g.light_holder.addChild(_loc5_);
               _loc5_.x += 32;
               _loc5_.y += 32;
               this.synchro(_loc5_ as MovieClip);
               _loc4_ = new Spot(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 375)
            {
               _loc4_ = new Coin(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 395)
            {
               _loc4_ = new AchievementCoin(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 396)
            {
               _loc4_ = new EasterEgg(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 397)
            {
               _loc4_ = new TriggerCoin(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 398)
            {
               _loc4_ = new TargetCoin(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 399)
            {
               _loc4_ = new Avatar(_loc5_,0,this.g);
               if(_loc4_.mc.parent == null)
               {
                  this.s.tiles.addChild(_loc4_.mc);
               }
            }
            else if(this.s.map_array[param2][param1] == 400)
            {
               _loc4_ = new Avatar(_loc5_,1,this.g);
               if(_loc4_.mc.parent == null)
               {
                  this.s.tiles.addChild(_loc4_.mc);
               }
            }
            else if(this.s.map_array[param2][param1] == 376)
            {
               _loc4_ = new Health(_loc5_,this.g);
            }
            else if(this.s.map_array[param2][param1] == 377 || this.s.map_array[param2][param1] == 378)
            {
               _loc5_.x += 32;
               _loc5_.y += 43;
               if(this.s.map_array[param2][param1] == 377)
               {
                  _loc4_ = new GunMan(LEFT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 378)
               {
                  _loc4_ = new GunMan(RIGHT,_loc5_,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] == 379 || this.s.map_array[param2][param1] == 380)
            {
               _loc5_.x += 32;
               _loc5_.y += 43;
               if(this.s.map_array[param2][param1] == 379)
               {
                  _loc4_ = new BladeMan(LEFT,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 380)
               {
                  _loc4_ = new BladeMan(RIGHT,_loc5_,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] == 381 || this.s.map_array[param2][param1] == 382)
            {
               _loc5_.x = param1 * this.s.scale;
               _loc5_.y = param2 * this.s.scale;
               _loc5_.x += 33;
               _loc5_.y += 20;
               this.g.monster_holder.addChild(_loc5_);
               if(this.s.map_array[param2][param1] == 381)
               {
                  _loc4_ = new Boss(Boss.FIRST,_loc5_,this.g);
               }
               else if(this.s.map_array[param2][param1] == 382)
               {
                  _loc4_ = new Boss(Boss.SECOND,_loc5_,this.g);
               }
            }
            else if(this.s.map_array[param2][param1] == 390)
            {
               _loc4_ = new Finish(_loc5_,this.g);
            }
            this.fixed = !_loc4_.free;
         }
         else if(this.s.map_array[param2][param1] != 0)
         {
            _loc4_ = new Clip(_loc5_,this.g);
         }
         if(_loc4_ != null)
         {
            _loc4_.map_x = _loc4_.init_x = param1;
            _loc4_.map_y = _loc4_.init_y = param2;
            _loc4_.tile_id = this.s.map_array[param2][param1];
            _loc4_.layer = this.s.current_layer;
            if(this.fixed)
            {
               this.s.map_array[param2][param1] = _loc4_;
               return _loc4_;
            }
            this.s.map_array[param2][param1] = 0;
         }
         return null;
      }
      
      public function synchro(param1:MovieClip) : *
      {
         param1.gotoAndPlay(this.g.frame_count % param1.totalFrames + 1);
      }
      
      public function generateBlock(param1:String, param2:Sprite, param3:Number, param4:Number) : *
      {
         var _loc5_:* = undefined;
         var _loc6_:MovieClip = null;
         if(this.g.blocks_in_play[param4][param3] != IN_PLAY)
         {
            _loc5_ = new Clip(param2,this.g);
            _loc5_.block = true;
            return _loc5_;
         }
         if(param1 == "static")
         {
            _loc5_ = new BlockClip(param2,this.g);
         }
         else if(param1 == "gun")
         {
            _loc5_ = new GunBlock(param2 as MovieClip,this.g);
         }
         else if(param1 == "electric")
         {
            _loc5_ = new ElectricBlock(param2,this.g);
         }
         else if(param1 == "field_door")
         {
            _loc5_ = new SecurityField(param2,this.g);
         }
         else if(param1 == "spawn")
         {
            _loc5_ = new SpawnBlock(param2,this.g);
         }
         _loc5_.b = new Block(param3 * this.g.scale,param4 * this.g.scale,this.g.scale,this.g.scale);
         if(param4 > 0 && isBlock(this.s.map_array[param4 - 1][param3]) || param4 == 0)
         {
            _loc5_.b.stack(UP);
         }
         if(param3 < this.s.width - 1 && isBlock(this.s.map_array[param4][param3 + 1]) || param3 == this.s.width - 1)
         {
            _loc5_.b.stack(RIGHT);
         }
         if(param4 < this.s.height - 1 && isBlock(this.s.map_array[param4 + 1][param3]) || param4 == this.s.height - 1)
         {
            _loc5_.b.stack(DOWN);
         }
         if(param3 > 0 && isBlock(this.s.map_array[param4][param3 - 1]) || param3 == 0)
         {
            _loc5_.b.stack(LEFT);
         }
         if(param1 == "electric")
         {
            _loc5_.b.attachable = false;
            if(!(_loc5_.b.stacked & UP))
            {
               _loc6_ = new ElectricStraightMC();
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & RIGHT))
            {
               _loc6_ = new ElectricStraightMC();
               _loc6_.x = this.g.scale - 1;
               _loc6_.rotation = 90;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & DOWN))
            {
               _loc6_ = new ElectricStraightMC();
               _loc6_.y = this.g.scale - 1;
               _loc6_.x = this.g.scale - 1;
               _loc6_.rotation = 180;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & LEFT))
            {
               _loc6_ = new ElectricStraightMC();
               _loc6_.y = this.g.scale - 1;
               _loc6_.rotation = -90;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & UP) && !(_loc5_.b.stacked & LEFT))
            {
               _loc6_ = new ElectricCornerMC();
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & UP) && !(_loc5_.b.stacked & RIGHT))
            {
               _loc6_ = new ElectricCornerMC();
               _loc6_.x = this.g.scale - 1;
               _loc6_.rotation = 90;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & DOWN) && !(_loc5_.b.stacked & RIGHT))
            {
               _loc6_ = new ElectricCornerMC();
               _loc6_.x = this.g.scale - 1;
               _loc6_.y = this.g.scale - 1;
               _loc6_.rotation = 180;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
            if(!(_loc5_.b.stacked & DOWN) && !(_loc5_.b.stacked & LEFT))
            {
               _loc6_ = new ElectricCornerMC();
               _loc6_.y = this.g.scale - 1;
               _loc6_.rotation = -90;
               _loc6_.gotoAndPlay((Math.random() * _loc6_.totalFrames >> 0) + 1);
               param2.addChild(_loc6_);
            }
         }
         return _loc5_;
      }
      
      public function generateSign(param1:int) : Sprite
      {
         return new Sprite();
      }
   }
}

