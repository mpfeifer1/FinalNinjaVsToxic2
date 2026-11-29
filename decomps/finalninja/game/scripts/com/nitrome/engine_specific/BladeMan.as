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
   
   public class BladeMan extends Encounter
   {
      
      public static const SPEED:Number = 6;
      
      public static const RUNNING:int = 1;
      
      public static const FALLING:int = 2;
      
      public static const WAITING:int = 4;
      
      public static const ATTACK:int = 8;
      
      public static const JUMP_ATTACK:int = 16;
      
      public static const DEFLECT:int = 32;
      
      public static const DEFEND:int = 128;
      
      public static const INTO_DEFEND:int = 254;
      
      public static const RECOVER:int = 64;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const RIGHT_ID:int = 380;
      
      public static const LEFT_ID:int = 379;
      
      public static const TEST_DEPTH:int = 5;
      
      private static const DAMPING_Y:Number = 0.99;
      
      private static const FLOOR_DEPTH:int = 6;
      
      private static const GRAVITY_Y:Number = 1.3;
      
      private static const width:int = 26;
      
      private static const height:int = 42;
      
      private static const DEFLECT_DELAY:int = 3;
      
      private static const INTO_DEFEND_DELAY:int = 8;
      
      private static const ATTACK_DELAY:int = 13;
      
      private static const JUMP_ATTACK_DELAY:int = 30;
      
      private static const ATTACK_DIST:int = 50;
      
      private static const JUMP_ATTACK_DIST:int = 150;
      
      private static const RECOVER_DELAY:int = 10;
      
      private static const JUMP_ATTACK_Y:Array = [-21,-21,-21,-21,-21,-21,-21,-21,-21,-51,-81,-121,-154,-169,-170,-170,-170,-170,-170,-170,-118,-58,-21,-21,-21,-21,-21,-21,-21,-21,-21];
      
      public var grid_y:int;
      
      public var grid_x:int;
      
      public var previous_state:int;
      
      public var dir:int;
      
      public var temp_y:Number;
      
      public var count:int;
      
      public var py:Number;
      
      public var collision_rect:Rect;
      
      public var state:int;
      
      public var health:int = 3;
      
      public var dot:Dot;
      
      public var platform:Boolean;
      
      public var attack_rect:Rect;
      
      public var scan:Line;
      
      public var cast:RayCastReport;
      
      public function BladeMan(param1:int, param2:Sprite, param3:Game)
      {
         super(param2,param3,true);
         has_main = true;
         has_collision = true;
         this.dir = param1;
         this.collision_rect = new Rect(x - (width >> 1),y - (height >> 1),26,42);
         this.attack_rect = new Rect();
         map_x = x * param3.SCALE >> 0;
         map_y = y * param3.SCALE >> 0;
         this.py = y;
         if(param3.blocks_in_play[map_y + 1][map_x] == param3.IN_PLAY)
         {
            this.platform = true;
            this.state = WAITING;
         }
         else
         {
            this.platform = false;
            this.state = FALLING;
         }
         if(param3.player != null)
         {
            this.scan = new Line(new Dot(param2.x,param2.y),param3.player);
         }
         reward = new HiddenInt(70);
      }
      
      public function verletY(param1:Number, param2:Number) : void
      {
         this.temp_y = y;
         y += param2 * (y - this.py) + param1;
         this.py = this.temp_y;
         map_y = y * g.SCALE >> 0;
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(this.state == ATTACK || this.state == JUMP_ATTACK)
         {
            if(this.state == JUMP_ATTACK)
            {
               if(this.count == 18 || this.count == 19)
               {
                  if(!param1.collision_rect.intersectsCircle(x,this.collision_rect.y + (height >> 1),40))
                  {
                     return;
                  }
               }
            }
            if(this.state == ATTACK)
            {
               if(this.count == 3 || this.count == 4)
               {
                  if(!param1.collision_rect.intersectsCircle(x,y - 5,40))
                  {
                     return;
                  }
               }
            }
            param1.hit();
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
            this.state = WAITING;
         }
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
         }
         else if(this.dir == LEFT)
         {
            x -= SPEED;
            this.scan.a.x -= SPEED;
         }
         map_x = x * g.SCALE >> 0;
         map_y = y * g.SCALE >> 0;
      }
      
      public function kill(param1:Number) : void
      {
         if(!active)
         {
            return;
         }
         NitromeGame.bonus.buddha.value = 0;
         active = false;
         var _loc2_:MovieClip = new BangSmallMC();
         _loc2_.x = mc.x;
         _loc2_.y = mc.y;
         g.explosion_holder.addChild(_loc2_);
         g.addDebris(_loc2_.x,_loc2_.y,param1 > 0 ? 10 : -10,"BorgDebris1","BorgDebris2","BorgDebris3","SwordDebris");
      }
      
      public function toString() : String
      {
         var _loc1_:String = "";
         if(this.state == ATTACK)
         {
            _loc1_ = "ATTACK";
         }
         else if(this.state == JUMP_ATTACK)
         {
            _loc1_ = "JUMP_ATTACK";
         }
         else if(this.state == RUNNING)
         {
            _loc1_ = "RUNNING";
         }
         else if(this.state == WAITING)
         {
            _loc1_ = "WAITING";
         }
         else if(this.state == RECOVER)
         {
            _loc1_ = "RECOVER";
         }
         else if(this.state == FALLING)
         {
            _loc1_ = "FALLING";
         }
         else if(this.state == INTO_DEFEND)
         {
            _loc1_ = "INTO_DEFEND";
         }
         else if(this.state == DEFEND)
         {
            _loc1_ = "DEFEND";
         }
         else if(this.state == DEFLECT)
         {
            _loc1_ = "DEFLECT";
         }
         return _loc1_ + ("(" + x + "," + y + ")" + this.count);
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - (width >> 1);
         this.collision_rect.y = y - (height >> 1);
         this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
         if(this.state == JUMP_ATTACK)
         {
            this.collision_rect.y = y + JUMP_ATTACK_Y[this.count];
            if(this.count == 9)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 46 : x - 20;
               this.attack_rect.y = y - 49;
               this.attack_rect.width = 72;
               this.attack_rect.height = 30;
            }
            else if(this.count == 11)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 43 : x - 23;
               this.attack_rect.y = y - 111;
               this.attack_rect.width = 72;
               this.attack_rect.height = 30;
            }
            else if(this.count == 18 || this.count == 19)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 48 : x - 46;
               this.attack_rect.y = y - 203;
               this.attack_rect.width = 92;
               this.attack_rect.height = 92;
            }
            else if(this.count == 20)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 39 : x + 9;
               this.attack_rect.y = y - 88;
               this.attack_rect.width = 30;
               this.attack_rect.height = 5;
            }
            else if(this.count >= 22 && this.count <= 24)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 39 : x + 9;
               this.attack_rect.y = y + 11;
               this.attack_rect.width = 30;
               this.attack_rect.height = 5;
            }
         }
         if(this.state == ATTACK)
         {
            if(this.count == 3 || this.count == 4)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 47 : x - 41;
               this.attack_rect.y = y - 65;
               this.attack_rect.width = 92;
               this.attack_rect.height = 92;
            }
            else if(this.count >= 5 && this.count <= 7)
            {
               this.attack_rect.x = this.dir == LEFT ? x - 39 : x + 9;
               this.attack_rect.y = y + 11;
               this.attack_rect.width = 30;
               this.attack_rect.height = 5;
            }
         }
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         if(!(this.state == WAITING || this.state == RECOVER))
         {
            if(!(this.state == ATTACK || this.state == JUMP_ATTACK))
            {
               this.previous_state = this.state;
               this.state = DEFLECT;
               this.count = 0;
            }
            return;
         }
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
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.attack_rect.intersects(param1);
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
         else if(this.state == WAITING || this.state == RECOVER)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "wait_right")
               {
                  (mc as MovieClip).gotoAndStop("wait_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "wait_left")
               {
                  (mc as MovieClip).gotoAndStop("wait_left");
               }
            }
         }
         else if(this.state == ATTACK)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "attack_right")
               {
                  (mc as MovieClip).gotoAndStop("attack_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "attack_left")
               {
                  (mc as MovieClip).gotoAndStop("attack_left");
               }
            }
         }
         else if(this.state == JUMP_ATTACK)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "jump_attack_right")
               {
                  (mc as MovieClip).gotoAndStop("jump_attack_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "jump_attack_left")
               {
                  (mc as MovieClip).gotoAndStop("jump_attack_left");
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
         else if(this.state == INTO_DEFEND)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "into_defend_right")
               {
                  (mc as MovieClip).gotoAndStop("into_defend_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "into_defend_left")
               {
                  (mc as MovieClip).gotoAndStop("into_defend_left");
               }
            }
         }
         else if(this.state == DEFEND)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "defend_right")
               {
                  (mc as MovieClip).gotoAndStop("defend_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "defend_left")
               {
                  (mc as MovieClip).gotoAndStop("defend_left");
               }
            }
         }
         else if(this.state == DEFLECT)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "deflect_right")
               {
                  (mc as MovieClip).gotoAndStop("deflect_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "deflect_left")
               {
                  (mc as MovieClip).gotoAndStop("deflect_left");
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
         if(!g.player.active)
         {
            this.state = WAITING;
         }
         if(this.state == WAITING)
         {
            if(this.scan != null)
            {
               this.scan.a.x = mc.x;
               this.scan.a.y = mc.y;
               this.scan.updateLine();
               this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
               if(g.player.active && this.cast.found && (g.player.x < x && this.dir == LEFT || g.player.x > x && this.dir == RIGHT))
               {
                  this.state = RUNNING;
               }
            }
            else if(g.player != null)
            {
               this.scan = new Line(new Dot(mc.x,mc.y),g.player);
            }
         }
         if(this.state == RUNNING)
         {
            this.move();
            this.scan.updateLine();
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
            if(g.player.active && g.player.state != Player.STEALTH && g.player.x < x - (width >> 1))
            {
               this.dir = LEFT;
               tile_id = LEFT_ID;
            }
            else if(g.player.active && g.player.state != Player.STEALTH && g.player.x > x + (width >> 1))
            {
               this.dir = RIGHT;
               tile_id = RIGHT_ID;
            }
            if(g.player.active && g.player.state != Player.STEALTH && g.player.map_y == map_y && Util.proximity(x,y,g.player.x,g.player.y,ATTACK_DIST))
            {
               this.state = ATTACK;
               this.count = 0;
            }
            else if(g.player.active && g.player.state != Player.STEALTH && this.cast.found && g.player.map_y < map_y && Util.proximity(x,y,g.player.x,g.player.y,JUMP_ATTACK_DIST))
            {
               this.state = JUMP_ATTACK;
               this.count = 0;
            }
            if(this.dir == RIGHT)
            {
               this.grid_x = (x + (width >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.state = INTO_DEFEND;
                  this.count = 0;
               }
               this.grid_y = (y + (height >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               if(g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.state = INTO_DEFEND;
                  this.count = 0;
               }
            }
            else if(this.dir == LEFT)
            {
               this.grid_x = (x - (width >> 1) - TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.state = INTO_DEFEND;
                  this.count = 0;
               }
               this.grid_y = (y + (height >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               if(g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.state = INTO_DEFEND;
                  this.count = 0;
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
         else if(this.state == INTO_DEFEND)
         {
            ++this.count;
            if(this.count >= INTO_DEFEND_DELAY)
            {
               this.state = DEFEND;
            }
         }
         else if(this.state == DEFEND)
         {
            if(g.player.state != Player.STEALTH && (this.dir == RIGHT && g.player.x < x || this.dir == LEFT && g.player.x > x))
            {
               this.state = RUNNING;
            }
         }
         else if(this.state == DEFLECT)
         {
            ++this.count;
            if(this.count >= DEFLECT_DELAY)
            {
               this.state = this.previous_state;
            }
         }
         else if(this.state == ATTACK)
         {
            ++this.count;
            if(this.count >= ATTACK_DELAY)
            {
               this.state = RECOVER;
               this.count = 0;
            }
         }
         else if(this.state == JUMP_ATTACK)
         {
            ++this.count;
            if(this.count >= JUMP_ATTACK_DELAY)
            {
               this.state = RECOVER;
               this.count = 0;
            }
         }
         else if(this.state == RECOVER)
         {
            ++this.count;
            if(this.count >= RECOVER_DELAY)
            {
               this.state = RUNNING;
               this.count = 0;
            }
         }
         this.updateAnimState();
         this.updateMC();
         this.updateCollisionRect();
      }
   }
}

