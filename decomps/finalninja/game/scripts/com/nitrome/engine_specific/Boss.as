package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Trig;
   import com.nitrome.engine.Util;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Boss extends Encounter
   {
      
      public static const HEALTH:int = 30;
      
      public static const FIRING_DELAY:int = 11;
      
      public static const FIRING_CHARGE_DELAY:int = 6;
      
      private static const COLS:Array = [16384146,16318714,15532282];
      
      private static const ALPHA:Array = [0.45,0.25,0.15];
      
      public static const SPEED:Number = 4;
      
      public static const TURN_SPEED:Number = 1;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const MOVING:int = 16;
      
      public static const STOPPED:int = 1;
      
      public static const INTO_GOING:int = 2;
      
      public static const GOING:int = 4;
      
      public static const STOPPING:int = 8;
      
      public static const DEAD:int = 16;
      
      public static const INTO_GOING_DELAY:int = 10;
      
      public static const STOPPING_DELAY:int = 10;
      
      public static const FIRST:int = 1;
      
      public static const SECOND:int = 2;
      
      public static const WOBBLE_STEP:int = 6;
      
      public static const WARM_UP_STEP:Number = 0.08;
      
      public static const SWORD_LENGTH:Number = 172;
      
      public static const TEST_DEPTH:Number = 172;
      
      public static const FLOOR_TEST_DEPTH:Number = 49;
      
      public static const ATTACK_RANGE:Number = 100;
      
      public static const SWORD_ANGLE:Number = 99;
      
      public static const BANG_DELAY:int = 75;
      
      private static const width:int = 54;
      
      private static const height:int = 54;
      
      public var collisions:int;
      
      public var sword:MovieClip;
      
      public var dir:int;
      
      public var count:int;
      
      public var wobble:int;
      
      public var state:int;
      
      public var target:Line;
      
      public var sword_target_rotation:Number;
      
      public var sword_rotation:Number;
      
      public var scan_holder:Sprite;
      
      public var type:int;
      
      public var flames_right:MovieClip;
      
      public var cast:RayCastReport;
      
      public var gun:MovieClip;
      
      public var strength:Number;
      
      public var firing_count:int;
      
      public var flames_left:MovieClip;
      
      public var grid_y:int;
      
      public var bang_count:int;
      
      public var on_screen:Boolean;
      
      public var grid_x:int;
      
      public var sword_state:int;
      
      public var collision_rect:Rect;
      
      public var angle:int = 0;
      
      public var health:int = 30;
      
      public var shield:Sprite;
      
      private var i:int;
      
      public var firing:Boolean;
      
      public var attack_rect:Rect;
      
      public var scan:Line;
      
      public function Boss(param1:int, param2:Sprite, param3:Game)
      {
         super(param2,param3,true);
         this.type = param1;
         this.firing_count = 0;
         this.strength = 0;
         has_main = true;
         var _loc4_:Dot = new Dot(x,y - 0);
         this.scan = new Line(_loc4_,new Dot(_loc4_.x,_loc4_.y - (param3.width + param3.height)));
         if(param3.player != null)
         {
            this.target = new Line(_loc4_,param3.player);
         }
         this.gun = new GunMC();
         this.gun.y -= 0;
         this.gun.rotation = -90;
         param2.addChildAt(this.gun,0);
         this.scan_holder = new Sprite();
         param2.addChildAt(this.scan_holder,0);
         if(param1 == SECOND)
         {
            this.sword = new ChainsawMC();
            param2.addChildAt(this.sword,0);
            this.sword_state = UP;
            this.sword_rotation = 0;
            this.sword_target_rotation = 0;
            this.flames_left = new FlamesLeftMC();
            this.flames_right = new FlamesRightMC();
            param2.addChild(this.flames_left);
            param2.addChild(this.flames_right);
            this.flames_left.alpha = 0;
            this.flames_right.alpha = 0;
         }
         var _loc5_:Sprite = new BossBackMC();
         param2.addChildAt(_loc5_,0);
         this.attack_rect = new Rect();
         this.collision_rect = new Rect(x - 38,y - 81,75,98);
         this.state = STOPPED;
         reward = new HiddenInt(1000);
         NitromeGame.timeline.enemy_health_panel.bar.scaleX = 1;
      }
      
      override public function unpause() : void
      {
         if(this.gun.currentFrame < 3)
         {
            this.gun.stop();
         }
         if(this.sword_state == MOVING)
         {
            this.sword.stop();
         }
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.attack_rect.intersects(param1);
      }
      
      public function fire() : void
      {
         ++this.firing_count;
         if(this.firing_count == FIRING_DELAY - FIRING_CHARGE_DELAY)
         {
            this.gun.gotoAndPlay("fire");
         }
         if(this.firing_count >= FIRING_DELAY)
         {
            NitromeGame.sound_manager.playSound("shot");
            g.createBullet(x + this.scan.dx * 55,this.gun.y + y + this.scan.dy * 55,(this.gun.rotation + 360) % 360);
            this.firing_count = 0;
            if(this.cast == null || this.cast != null && !this.cast.found)
            {
               this.firing = false;
            }
         }
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
      
      public function updateAnimState() : void
      {
         if(this.state == INTO_GOING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "go_right")
               {
                  (mc as MovieClip).gotoAndStop("go_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "go_left")
               {
                  (mc as MovieClip).gotoAndStop("go_left");
               }
            }
         }
         else if(this.state == STOPPING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "stop_right")
               {
                  (mc as MovieClip).gotoAndStop("stop_right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "stop_left")
               {
                  (mc as MovieClip).gotoAndStop("stop_left");
               }
            }
         }
         else if(this.state == GOING)
         {
            if(this.dir == RIGHT)
            {
               if((mc as MovieClip).currentLabel != "right")
               {
                  (mc as MovieClip).gotoAndStop("right");
               }
            }
            else if(this.dir == LEFT)
            {
               if((mc as MovieClip).currentLabel != "left")
               {
                  (mc as MovieClip).gotoAndStop("left");
               }
            }
         }
         else if(this.state == STOPPED)
         {
            if((mc as MovieClip).currentLabel != "stopped")
            {
               (mc as MovieClip).gotoAndStop("stopped");
            }
         }
         else if(this.state == DEAD)
         {
            if((mc as MovieClip).currentLabel != "dead")
            {
               (mc as MovieClip).gotoAndStop("dead");
            }
         }
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         param1.hit();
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
      
      public function main() : void
      {
         var _loc1_:Number = NaN;
         if(this.state != DEAD)
         {
            if(this.type == SECOND)
            {
               if(this.sword_state == RIGHT || this.sword_state == LEFT)
               {
                  if(this.sword_state == RIGHT)
                  {
                     if(this.flames_right.alpha < 1)
                     {
                        this.flames_right.alpha += 0.2;
                     }
                     this.attack_rect.x = x + 49;
                     this.attack_rect.y = y - 10;
                  }
                  if(this.sword_state == LEFT)
                  {
                     if(this.flames_left.alpha < 1)
                     {
                        this.flames_left.alpha += 0.2;
                     }
                     this.attack_rect.x = x - 172;
                     this.attack_rect.y = y - 10;
                  }
                  if(g.player.y < y)
                  {
                     this.sword_state = MOVING;
                     this.sword_target_rotation = 0;
                     this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
                     this.sword.stop();
                  }
                  else if(this.sword_state == LEFT && g.player.x > x)
                  {
                     this.sword_state = MOVING;
                     this.sword_target_rotation = SWORD_ANGLE;
                     this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
                     this.sword.stop();
                  }
                  else if(this.sword_state == RIGHT && g.player.x < x)
                  {
                     this.sword_state = MOVING;
                     this.sword_target_rotation = -SWORD_ANGLE;
                     this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
                     this.sword.stop();
                  }
               }
               else if(this.sword_state == UP)
               {
                  this.attack_rect.x = x - 23;
                  this.attack_rect.y = y - 172;
                  if(g.player.y >= y)
                  {
                     if(g.player.x <= x)
                     {
                        this.sword_state = MOVING;
                        this.sword_target_rotation = -SWORD_ANGLE;
                        this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
                        this.sword.stop();
                     }
                     else if(g.player.x > x)
                     {
                        this.sword_state = MOVING;
                        this.sword_target_rotation = SWORD_ANGLE;
                        this.attack_rect.x = this.attack_rect.y = this.attack_rect.width = this.attack_rect.height = 0;
                        this.sword.stop();
                     }
                  }
               }
               else if(this.sword_state == MOVING)
               {
                  if(this.flames_left.alpha > 0)
                  {
                     this.flames_left.alpha -= 0.2;
                  }
                  if(this.flames_right.alpha > 0)
                  {
                     this.flames_right.alpha -= 0.2;
                  }
                  if(this.sword_target_rotation < this.sword_rotation)
                  {
                     this.sword_rotation -= TURN_SPEED * 5;
                  }
                  else if(this.sword_target_rotation > this.sword_rotation)
                  {
                     this.sword_rotation += TURN_SPEED * 5;
                  }
                  if(Math.abs(this.sword_target_rotation - this.sword_rotation) < 10)
                  {
                     this.sword_rotation = this.sword_target_rotation;
                     if(this.sword_target_rotation == 0)
                     {
                        this.sword_state = UP;
                        this.attack_rect.x = x - 23;
                        this.attack_rect.y = y - 172;
                        this.attack_rect.width = 48;
                        this.attack_rect.height = 123;
                     }
                     else if(this.sword_target_rotation == SWORD_ANGLE)
                     {
                        this.sword_state = RIGHT;
                        this.attack_rect.x = x + 49;
                        this.attack_rect.y = y - 10;
                        this.attack_rect.width = 123;
                        this.attack_rect.height = 48;
                     }
                     else if(this.sword_target_rotation == -SWORD_ANGLE)
                     {
                        this.sword_state = LEFT;
                        this.attack_rect.x = x - 172;
                        this.attack_rect.y = y - 10;
                        this.attack_rect.width = 123;
                        this.attack_rect.height = 48;
                     }
                     this.sword.gotoAndPlay(1);
                  }
                  this.sword.rotation = this.sword_rotation;
               }
            }
            if(this.firing)
            {
               this.fire();
            }
            else
            {
               if(this.target != null && g.player.state != Player.STEALTH)
               {
                  this.target.updateLine();
                  _loc1_ = this.target.vx * this.scan.lx + this.target.vy * this.scan.ly;
                  if(_loc1_ <= -100)
                  {
                     this.gun.rotation += TURN_SPEED * 5;
                  }
                  else if(_loc1_ < 0)
                  {
                     this.gun.rotation += TURN_SPEED;
                  }
                  else if(_loc1_ < 100)
                  {
                     this.gun.rotation -= TURN_SPEED;
                  }
                  else if(_loc1_ >= 100)
                  {
                     this.gun.rotation -= TURN_SPEED * 5;
                  }
               }
               else if(g.player != null)
               {
                  this.target = new Line(this.scan.a,g.player);
               }
               if(g.player.state != Player.STEALTH && this.cast != null && this.cast.found)
               {
                  if(!Util.proximity(g.player.x,g.player.y,x,y,60) && !this.firing && this.strength >= 1)
                  {
                     this.firing = true;
                  }
               }
            }
            this.rotate();
         }
         if(this.state == DEAD)
         {
            --this.bang_count;
            if(this.bang_count == 0)
            {
               if(this.type == FIRST)
               {
                  Util.stopClips(mc);
                  (mc as MovieClip).gotoAndStop("stopped");
                  g.levelComplete();
               }
               else if(this.type == SECOND)
               {
                  this.kill(0);
                  g.levelComplete();
               }
               return;
            }
            if(this.bang_count < 2)
            {
               (mc as MovieClip).gotoAndStop("stopped");
               Util.stopClips(mc);
               return;
            }
         }
         else if(this.state == STOPPED)
         {
            if(g.player.state != Player.STEALTH)
            {
               if(g.player.y >= y)
               {
                  if(g.player.x <= x)
                  {
                     if(x - g.player.x > SWORD_LENGTH && !(this.collisions & LEFT))
                     {
                        this.dir = LEFT;
                        this.state = INTO_GOING;
                        this.count = 0;
                        this.collisions = 0;
                     }
                     else if(x - g.player.x < ATTACK_RANGE && !(this.collisions & RIGHT))
                     {
                        this.dir = RIGHT;
                        this.state = INTO_GOING;
                        this.count = 0;
                        this.collisions = 0;
                     }
                  }
                  else if(g.player.x > x)
                  {
                     if(g.player.x - x > SWORD_LENGTH && !(this.collisions & RIGHT))
                     {
                        this.dir = RIGHT;
                        this.state = INTO_GOING;
                        this.count = 0;
                        this.collisions = 0;
                     }
                     else if(g.player.x - x < ATTACK_RANGE && !(this.collisions & LEFT))
                     {
                        this.dir = LEFT;
                        this.state = INTO_GOING;
                        this.count = 0;
                        this.collisions = 0;
                     }
                  }
               }
               else if(g.player.x <= x)
               {
                  if(x - g.player.x > SWORD_LENGTH && !(this.collisions & LEFT))
                  {
                     this.dir = LEFT;
                     this.state = INTO_GOING;
                     this.count = 0;
                     this.collisions = 0;
                  }
                  else if(x - g.player.x < ATTACK_RANGE && !(this.collisions & RIGHT))
                  {
                     this.dir = RIGHT;
                     this.state = INTO_GOING;
                     this.count = 0;
                     this.collisions = 0;
                  }
               }
               else if(g.player.x > x)
               {
                  if(g.player.x - x > SWORD_LENGTH && !(this.collisions & RIGHT))
                  {
                     this.dir = RIGHT;
                     this.state = INTO_GOING;
                     this.count = 0;
                     this.collisions = 0;
                  }
                  else if(g.player.x - x < ATTACK_RANGE && !(this.collisions & LEFT))
                  {
                     this.dir = LEFT;
                     this.state = INTO_GOING;
                     this.count = 0;
                     this.collisions = 0;
                  }
               }
            }
         }
         else if(this.state == INTO_GOING || this.state == GOING)
         {
            if(this.dir == RIGHT)
            {
               this.grid_x = (x + (width >> 1) + TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.state = STOPPING;
                  this.count = 0;
                  this.collisions |= RIGHT;
               }
               this.grid_y = (y + FLOOR_TEST_DEPTH) * g.SCALE >> 0;
               if(g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.state = STOPPING;
                  this.count = 0;
                  this.collisions |= RIGHT;
               }
            }
            else if(this.dir == LEFT)
            {
               this.grid_x = (x - (width >> 1) - TEST_DEPTH) * g.SCALE >> 0;
               this.grid_y = map_y;
               if(g.blocks_in_play[this.grid_y][this.grid_x] == g.IN_PLAY)
               {
                  this.state = STOPPING;
                  this.count = 0;
                  this.collisions |= LEFT;
               }
               this.grid_y = (y + FLOOR_TEST_DEPTH) * g.SCALE >> 0;
               if(g.blocks_in_play[this.grid_y][this.grid_x] != g.IN_PLAY)
               {
                  this.state = STOPPING;
                  this.count = 0;
                  this.collisions |= LEFT;
               }
            }
            if(g.player.y >= y)
            {
               if(g.player.x < x - ATTACK_RANGE && g.player.x > x - SWORD_LENGTH || g.player.x > x + ATTACK_RANGE && g.player.x < x + SWORD_LENGTH)
               {
                  this.state = STOPPING;
                  this.count = 0;
               }
            }
            else if(g.player.x < x && g.player.x > x - ATTACK_RANGE || g.player.x > x && g.player.x < x + ATTACK_RANGE)
            {
               this.state = STOPPING;
               this.count = 0;
            }
            if(this.state == INTO_GOING)
            {
               ++this.count;
               if(this.count >= INTO_GOING_DELAY)
               {
                  this.state = GOING;
               }
            }
            if(this.state != STOPPING)
            {
               this.move();
            }
         }
         else if(this.state == STOPPING)
         {
            ++this.count;
            if(this.count >= STOPPING)
            {
               this.state = STOPPED;
            }
         }
         this.on_screen = Util.onScreen(x,y,g,100);
         if(this.on_screen)
         {
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
         }
         if(this.strength < 1 && this.on_screen)
         {
            this.strength += WARM_UP_STEP;
         }
         else if(this.strength > 0)
         {
            this.strength -= WARM_UP_STEP;
         }
         this.updateAnimState();
         this.updateMC();
         this.updateCollisionRect();
      }
      
      public function kill(param1:Number) : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         var _loc2_:MovieClip = new BangMegaMC();
         _loc2_.x = mc.x;
         _loc2_.y = mc.y;
         g.explosion_holder.addChild(_loc2_);
         g.shake_count = 1;
         g.addDebris(mc.x,mc.y,param1 > 0 ? 10 : -10,"BossDebris1","BossDebris2","BossDebris3","BossDebris4","BossDebris5","BossDebris6");
      }
      
      public function rotate() : void
      {
         this.scan.dx = Trig.cos[(this.gun.rotation + 360) % 360];
         this.scan.dy = Trig.sin[(this.gun.rotation + 360) % 360];
         this.scan.vx = this.scan.dx * this.scan.len;
         this.scan.vy = this.scan.dy * this.scan.len;
         this.scan.b.x = this.scan.a.x + this.scan.vx;
         this.scan.b.y = this.scan.a.y + this.scan.vy;
         this.scan.rx = -this.scan.dy;
         this.scan.ry = this.scan.dx;
         this.scan.lx = this.scan.dy;
         this.scan.ly = -this.scan.dx;
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         if(this.state == DEAD)
         {
            return;
         }
         --this.health;
         NitromeGame.sound_manager.playSound("cough");
         NitromeGame.timeline.enemy_health_panel.bar.scaleX = 1 / HEALTH * this.health;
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
            g.addScore(reward.value);
            this.state = DEAD;
            g.god_mode = true;
            this.bang_count = BANG_DELAY;
         }
      }
      
      public function toString() : String
      {
         var _loc1_:String = "";
         if(this.state == INTO_GOING)
         {
            _loc1_ = "INTO_GOING";
         }
         else if(this.state == GOING)
         {
            _loc1_ = "GOING";
         }
         else if(this.state == STOPPING)
         {
            _loc1_ = "STOPPING";
         }
         else if(this.state == STOPPED)
         {
            _loc1_ = "STOPPED";
         }
         if(this.sword_state == UP)
         {
            _loc1_ += " UP";
         }
         else if(this.sword_state == RIGHT)
         {
            _loc1_ += " RIGHT";
         }
         else if(this.sword_state == LEFT)
         {
            _loc1_ += " LEFT";
         }
         else if(this.sword_state == MOVING)
         {
            _loc1_ += " MOVING";
         }
         return _loc1_ + ("(" + x + "," + y + ")" + this.count);
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - 38;
         this.collision_rect.y = y - 81;
      }
   }
}

