package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Util;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class GunMan extends Encounter
   {
      
      public static const FIRING_DELAY:int = 11;
      
      public static const FIRING_CHARGE_DELAY:int = 8;
      
      public static const SPEED:Number = 4;
      
      public static const RUNNING:int = 1;
      
      public static const FALLING:int = 2;
      
      public static const FIRING:int = 4;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const RIGHT_ID:int = 378;
      
      public static const LEFT_ID:int = 377;
      
      public static const TEST_DEPTH:int = 5;
      
      private static const DAMPING_Y:Number = 0.99;
      
      private static const FLOOR_DEPTH:int = 6;
      
      private static const GRAVITY_Y:Number = 1.3;
      
      private static const width:int = 26;
      
      private static const height:int = 42;
      
      public var grid_y:int;
      
      public var firing_count:int;
      
      public var dot:Dot;
      
      public var dir:int;
      
      public var temp_y:Number;
      
      public var py:Number;
      
      public var state:int;
      
      public var grid_x:int;
      
      public var collision_rect:Rect;
      
      public var health:int = 2;
      
      public var platform:Boolean;
      
      public var scan:Line;
      
      public var cast:RayCastReport;
      
      public function GunMan(param1:int, param2:Sprite, param3:Game)
      {
         super(param2,param3,true);
         has_main = true;
         has_collision = true;
         this.dir = param1;
         this.collision_rect = new Rect(x - (width >> 1),y - (height >> 1),26,42);
         map_x = x * param3.SCALE >> 0;
         map_y = y * param3.SCALE >> 0;
         this.py = y;
         if(param3.blocks_in_play[map_y + 1][map_x] == param3.IN_PLAY)
         {
            this.platform = true;
            this.state = RUNNING;
         }
         else
         {
            this.platform = false;
            this.state = FALLING;
         }
         var _loc4_:Dot = new Dot(param2.x + 0.5,param2.y + 0.5);
         if(param1 == RIGHT)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x + (param3.width + param3.height),_loc4_.y));
         }
         else if(param1 == LEFT)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x - (param3.width + param3.height),_loc4_.y));
         }
         reward = new HiddenInt(40);
      }
      
      public function verletY(param1:Number, param2:Number) : void
      {
         this.temp_y = y;
         y += param2 * (y - this.py) + param1;
         this.py = this.temp_y;
         this.scan.a.y = y;
         this.scan.b.y = y;
         map_y = y * g.SCALE >> 0;
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(!Util.proximity(param1.x,param1.y,x,y,60) && this.state != FIRING)
         {
            this.state = FIRING;
         }
      }
      
      public function findFloor() : void
      {
         if(g.blocks_in_play[map_y + 1][map_x] == g.IN_PLAY)
         {
            if(map_x * g.scale > -1 + x + (width >> 1) || map_x * g.scale + g.scale - 1 < x - (width >> 1))
            {
               return;
            }
            if(y + (height >> 1) < (map_y + 1) * g.scale || y + (height >> 1) > (map_y + 1) * g.scale + FLOOR_DEPTH + (y - this.py))
            {
               return;
            }
            this.platform = true;
            y = (map_y + 1) * g.scale - (height >> 1);
            this.updateCollisionRect();
            this.state = RUNNING;
         }
      }
      
      public function kill(param1:Number) : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         NitromeGame.bonus.buddha.value = 0;
         var _loc2_:MovieClip = new BangSmallMC();
         _loc2_.x = mc.x;
         _loc2_.y = mc.y;
         g.explosion_holder.addChild(_loc2_);
         g.addDebris(_loc2_.x,_loc2_.y,param1 > 0 ? 10 : -10,"BorgDebris1","BorgDebris2","BorgDebris3","SmallGunDebris");
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
      
      public function move() : void
      {
         if(this.dir == RIGHT)
         {
            x += SPEED;
            this.scan.a.x += SPEED;
            this.scan.b.x += SPEED;
         }
         else if(this.dir == LEFT)
         {
            x -= SPEED;
            this.scan.a.x -= SPEED;
            this.scan.b.x -= SPEED;
         }
         map_x = x * g.SCALE >> 0;
         map_y = y * g.SCALE >> 0;
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         --this.health;
         var _loc2_:MovieClip = new HitSparkMC();
         _loc2_.x = param1.x >> 0;
         _loc2_.y = param1.y >> 0;
         var _loc3_:int = this.collision_rect.sideOf(param1.x,param1.y);
         if(_loc3_ != UP)
         {
            if(_loc3_ == RIGHT)
            {
               _loc2_.rotation = 90;
            }
            else if(_loc3_ == DOWN)
            {
               _loc2_.rotation = 180;
            }
            else if(_loc3_ == LEFT)
            {
               _loc2_.rotation = 270;
            }
         }
         g.effect_holder.addChild(_loc2_);
         if(this.health <= 0)
         {
            if(!spawned)
            {
               g.addScore(reward.value);
            }
            else
            {
               g.addScore(reward.value / 10);
            }
            this.kill(param1.x - param1.px);
            NitromeGame.sound_manager.playSound("smithdie");
         }
         else
         {
            NitromeGame.sound_manager.playSound("smithhit");
         }
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - (width >> 1);
         this.collision_rect.y = y - (height >> 1);
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         if(g.player.state == Player.STEALTH)
         {
            return false;
         }
         if(this.cast != null)
         {
            return this.cast.found;
         }
         return false;
      }
      
      public function fire() : void
      {
         ++this.firing_count;
         if(this.firing_count == FIRING_CHARGE_DELAY)
         {
            NitromeGame.sound_manager.playSound("shot");
            g.createBullet(x + (this.dir == RIGHT ? 41 : -41),y + 9,this.dir == RIGHT ? 0 : 180);
         }
         if(this.firing_count >= FIRING_DELAY)
         {
            this.firing_count = 0;
            if(this.cast == null || this.cast != null && !this.cast.found)
            {
               this.state = RUNNING;
            }
         }
      }
      
      public function updateAnimState() : void
      {
         if(this.state == RUNNING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "run_right")
               {
                  (mc as MovieClip).gotoAndStop("run_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "run_left")
               {
                  (mc as MovieClip).gotoAndStop("run_left");
               }
            }
         }
         else if(this.state == FALLING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "fall_right")
               {
                  (mc as MovieClip).gotoAndStop("fall_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "fall_left")
               {
                  (mc as MovieClip).gotoAndStop("fall_left");
               }
            }
         }
         else if(this.state == FIRING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "fire_right")
               {
                  (mc as MovieClip).gotoAndStop("fire_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "fire_left")
               {
                  (mc as MovieClip).gotoAndStop("fire_left");
               }
            }
         }
      }
      
      public function main() : void
      {
         if(!g.scroller.contains(x,y))
         {
            remove();
            return;
         }
         if(this.state == RUNNING)
         {
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
            this.move();
            if(this.dir == RIGHT)
            {
               this.grid_x = (x + (width >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.dir = LEFT;
                  tile_id = LEFT_ID;
                  this.scan.b.x -= this.scan.len * 2;
                  this.scan.updateLine();
               }
               this.grid_y = (y + (height >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               if(isFinite(g.block_map[this.grid_y][this.grid_x]) || g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.dir = LEFT;
                  tile_id = LEFT_ID;
                  this.scan.b.x -= this.scan.len * 2;
                  this.scan.updateLine();
               }
            }
            else if(this.dir == LEFT)
            {
               this.grid_x = (x - (width >> 1) - TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.dir = RIGHT;
                  tile_id = RIGHT_ID;
                  this.scan.b.x += this.scan.len * 2;
                  this.scan.updateLine();
               }
               this.grid_y = (y + (height >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               if(isFinite(g.block_map[this.grid_y][this.grid_x]) || g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.dir = RIGHT;
                  tile_id = RIGHT_ID;
                  this.scan.b.x += this.scan.len * 2;
                  this.scan.updateLine();
               }
            }
         }
         else if(this.state == FALLING)
         {
            this.findFloor();
            if(this.platform == false)
            {
               this.verletY(GRAVITY_Y,DAMPING_Y);
            }
         }
         else if(this.state == FIRING)
         {
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
            this.fire();
         }
         this.updateAnimState();
         this.updateMC();
         this.updateCollisionRect();
      }
   }
}

