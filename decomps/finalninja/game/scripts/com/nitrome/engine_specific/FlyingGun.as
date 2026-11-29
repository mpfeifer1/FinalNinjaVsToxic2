package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Trig;
   import com.nitrome.engine.Util;
   import flash.display.BlendMode;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class FlyingGun extends Encounter
   {
      
      public static const FIRING_DELAY:int = 11;
      
      public static const FIRING_CHARGE_DELAY:int = 6;
      
      private static const COLS:Array = [16384146,16318714,15532282];
      
      private static const ALPHA:Array = [0.45,0.25,0.15];
      
      public static const SPEED:Number = 4;
      
      public static const TURN_SPEED:Number = 3;
      
      public static const MOVING:int = 1;
      
      public static const TURNING:int = 2;
      
      public static const FIRING:int = 4;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const UP_ID:int = 367;
      
      public static const RIGHT_ID:int = 366;
      
      public static const DOWN_ID:int = 365;
      
      public static const LEFT_ID:int = 368;
      
      public static const WOBBLE_STEP:int = 6;
      
      public static const WARM_UP_STEP:Number = 0.08;
      
      public var best_node:Node;
      
      public var dir:int;
      
      public var wobble:int;
      
      public var state:int;
      
      public var cast:RayCastReport;
      
      public var gun:MovieClip;
      
      public var strength:Number;
      
      public var firing_count:int;
      
      public var previous_state:int;
      
      public var on_screen:Boolean;
      
      public var best_h:int;
      
      public var angle:int = 0;
      
      public var collision_rect:Rect;
      
      public var health:int = 3;
      
      public var shield:Sprite;
      
      private var i:int;
      
      public var r:Number;
      
      public var nodes:Array;
      
      public var scan:Line;
      
      public function FlyingGun(param1:int, param2:MovieClip, param3:Game)
      {
         super(param2,param3,true);
         has_main = true;
         has_collision = true;
         this.dir = param1;
         this.firing_count = 0;
         this.strength = 0;
         map_x = init_x = x * param3.SCALE >> 0;
         map_y = init_y = y * param3.SCALE >> 0;
         this.nodes = new Array();
         this.nodes[0] = new Node();
         this.nodes[1] = new Node();
         this.nodes[2] = new Node();
         this.nodes[3] = new Node();
         this.gun = new GunMC();
         if(param3.alert_state == param3.INACTIVE || param3.player == null)
         {
            this.selectPatrolPath();
         }
         else
         {
            this.selectSeekPath();
         }
         this.state = MOVING;
         this.collision_rect = new Rect(x - 16,y - 16,32,50);
         if(this.dir == DOWN)
         {
            this.gun.rotation = this.angle = 90;
         }
         else if(this.dir == RIGHT)
         {
            this.gun.rotation = this.angle = 0;
         }
         else if(this.dir == UP)
         {
            this.gun.rotation = this.angle = -90;
         }
         else if(this.dir == LEFT)
         {
            this.gun.rotation = this.angle = 180;
         }
         var _loc4_:Dot = new Dot(param2.x + 0.5,param2.y + 0.5);
         if(param1 == DOWN)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x,_loc4_.y + (param3.width + param3.height)));
         }
         else if(param1 == RIGHT)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x + (param3.width + param3.height),_loc4_.y));
         }
         else if(param1 == UP)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x,_loc4_.y - (param3.width + param3.height)));
         }
         else if(param1 == LEFT)
         {
            this.scan = new Line(_loc4_,new Dot(_loc4_.x - (param3.width + param3.height),_loc4_.y));
         }
         this.rotate();
         param2.addChildAt(this.gun,0);
         this.shield = new SmallShieldMC();
         this.shield.blendMode = BlendMode.LIGHTEN;
         param2.addChild(this.shield);
         reward = new HiddenInt(70);
      }
      
      override public function unpause() : void
      {
         if(this.gun.currentFrame < 3)
         {
            this.gun.stop();
         }
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
      
      public function selectPatrolPath() : void
      {
         if(this.dir == UP || this.dir == DOWN)
         {
            if(this.dir == UP)
            {
               if(map_y == 0 || !(g.block_map[map_y - 1][map_x] == 0 || g.block_map[map_y - 1][map_x] == null))
               {
                  this.dir = DOWN;
                  tile_id = DOWN_ID;
                  this.angle = 90;
                  this.state = TURNING;
               }
            }
            else if(this.dir == DOWN)
            {
               if(map_y == g.scroller.height - 1 || !(g.block_map[map_y + 1][map_x] == 0 || g.block_map[map_y + 1][map_x] == null))
               {
                  this.dir = UP;
                  tile_id = UP_ID;
                  this.angle = -90;
                  this.state = TURNING;
                  this.gun.rotation += 1;
               }
            }
         }
         else if(this.dir == RIGHT || this.dir == LEFT)
         {
            if(this.dir == LEFT)
            {
               if(map_x == 0 || !(g.block_map[map_y][map_x - 1] == 0 || g.block_map[map_y][map_x - 1] == null))
               {
                  this.dir = RIGHT;
                  tile_id = RIGHT_ID;
                  this.angle = 0;
                  this.state = TURNING;
                  this.gun.rotation += 1;
               }
            }
            else if(this.dir == RIGHT)
            {
               if(map_x == g.scroller.width - 1 || !(g.block_map[map_y][map_x + 1] == 0 || g.block_map[map_y][map_x + 1] == null))
               {
                  this.dir = LEFT;
                  tile_id = LEFT_ID;
                  this.angle = 180;
                  this.state = TURNING;
               }
            }
         }
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
         this.wobble = (this.wobble + WOBBLE_STEP) % 360;
         if(this.cast != null)
         {
            this.i = 1;
            while(this.i < 4)
            {
               g.scan_holder.graphics.lineStyle(this.i * 3,COLS[this.i - 1],this.strength * (ALPHA[this.i - 1] + Math.abs(Trig.sin[this.wobble] * 0.25)));
               g.scan_holder.graphics.moveTo(mc.x,mc.y);
               g.scan_holder.graphics.lineTo(this.cast.ax,this.cast.ay);
               ++this.i;
            }
         }
         if(this.state != FIRING)
         {
            if(this.shield.alpha < 0.6)
            {
               this.shield.alpha += WARM_UP_STEP;
            }
            else if(this.shield.alpha > 0.6)
            {
               this.shield.alpha -= WARM_UP_STEP;
            }
         }
         else if(this.shield.alpha > 0)
         {
            this.shield.alpha -= WARM_UP_STEP * 2;
         }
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
         if(this.firing_count == FIRING_DELAY - FIRING_CHARGE_DELAY)
         {
            this.gun.gotoAndPlay("fire");
         }
         if(this.firing_count >= FIRING_DELAY)
         {
            NitromeGame.sound_manager.playSound("shot");
            g.createBullet(x + this.scan.dx * 55,y + this.scan.dy * 55,(this.gun.rotation + 360) % 360);
            this.firing_count = 0;
            if(this.cast == null || this.cast != null && !this.cast.found)
            {
               this.state = this.previous_state;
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
         if(this.state == MOVING)
         {
            this.move();
            if(this.dir == UP || this.dir == DOWN)
            {
               if((y - 32) * g.SCALE == map_y)
               {
                  if(g.alert_state == g.ACTIVE)
                  {
                     this.selectSeekPath();
                  }
                  else if(g.alert_state == g.INACTIVE)
                  {
                     this.selectPatrolPath();
                  }
               }
            }
            else if(this.dir == LEFT || this.dir == RIGHT)
            {
               if((x - 32) * g.SCALE == map_x)
               {
                  if(g.alert_state == g.ACTIVE)
                  {
                     this.selectSeekPath();
                  }
                  else if(g.alert_state == g.INACTIVE)
                  {
                     this.selectPatrolPath();
                  }
               }
            }
         }
         else if(this.state == TURNING)
         {
            if(Math.abs(this.angle - this.gun.rotation) <= TURN_SPEED)
            {
               this.gun.rotation = this.angle;
               this.state = MOVING;
            }
            else
            {
               this.r = this.gun.rotation;
               this.r += Math.abs(this.angle - this.r) > 180 ? (this.r < this.angle ? 360 : -360) : 0;
               this.r += this.angle - this.r > 0 ? TURN_SPEED : -TURN_SPEED;
               this.gun.rotation = this.r;
            }
            this.rotate();
         }
         else if(this.state == FIRING)
         {
            this.fire();
         }
         this.on_screen = Util.onScreen(x,y,g,100);
         if(this.on_screen)
         {
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
         }
         else
         {
            this.cast = null;
         }
         if(this.strength < 1 && this.on_screen)
         {
            this.strength += WARM_UP_STEP;
         }
         else if(this.strength > 0)
         {
            this.strength -= WARM_UP_STEP;
         }
         this.updateMC();
         this.updateCollisionRect();
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(this.state != FIRING && this.strength >= 1 && !Util.proximity(param1.x,param1.y,x,y,60))
         {
            this.previous_state = this.state;
            this.state = FIRING;
         }
      }
      
      public function move() : void
      {
         if(this.dir == UP)
         {
            y -= SPEED;
            this.scan.a.y -= SPEED;
            this.scan.b.y -= SPEED;
         }
         else if(this.dir == RIGHT)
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
         else if(this.dir == DOWN)
         {
            y += SPEED;
            this.scan.a.y += SPEED;
            this.scan.b.y += SPEED;
         }
         map_x = x * g.SCALE >> 0;
         map_y = y * g.SCALE >> 0;
      }
      
      public function selectSeekPath() : void
      {
         this.best_h = int.MAX_VALUE;
         this.nodes[3].x = map_x;
         this.nodes[3].y = map_y - 1;
         this.nodes[3].walkable = map_y > 0 && (g.block_map[this.nodes[3].y][this.nodes[3].x] == 0 || g.block_map[this.nodes[3].y][this.nodes[3].x] == null);
         this.nodes[3].setH(g.player.map_x,g.player.map_y);
         this.nodes[0].x = map_x + 1;
         this.nodes[0].y = map_y;
         this.nodes[0].walkable = map_x < g.scroller.width - 1 && (g.block_map[this.nodes[0].y][this.nodes[0].x] == 0 || g.block_map[this.nodes[0].y][this.nodes[0].x] == null);
         this.nodes[0].setH(g.player.map_x,g.player.map_y);
         this.nodes[1].x = map_x;
         this.nodes[1].y = map_y + 1;
         this.nodes[1].walkable = map_y < g.scroller.height - 1 && (g.block_map[this.nodes[1].y][this.nodes[1].x] == 0 || g.block_map[this.nodes[1].y][this.nodes[1].x] == null);
         this.nodes[1].setH(g.player.map_x,g.player.map_y);
         this.nodes[2].x = map_x - 1;
         this.nodes[2].y = map_y;
         this.nodes[2].walkable = map_x > 0 && (g.block_map[this.nodes[2].y][this.nodes[2].x] == 0 || g.block_map[this.nodes[2].y][this.nodes[2].x] == null);
         this.nodes[2].setH(g.player.map_x,g.player.map_y);
         var _loc1_:int = 0;
         while(_loc1_ < this.nodes.length)
         {
            if(Boolean(this.nodes[_loc1_].walkable) && this.nodes[_loc1_].h < this.best_h)
            {
               this.best_h = this.nodes[_loc1_].h;
               this.best_node = this.nodes[_loc1_];
            }
            _loc1_++;
         }
         if(this.best_node.y < map_y)
         {
            if(this.dir != UP)
            {
               this.dir = UP;
               this.angle = -90;
               this.state = TURNING;
               tile_id = UP_ID;
            }
         }
         else if(this.best_node.x > map_x)
         {
            if(this.dir != RIGHT)
            {
               this.dir = RIGHT;
               this.angle = 0;
               this.state = TURNING;
               tile_id = RIGHT_ID;
            }
         }
         else if(this.best_node.y > map_y)
         {
            if(this.dir != DOWN)
            {
               this.dir = DOWN;
               this.angle = 90;
               this.state = TURNING;
               tile_id = DOWN_ID;
            }
         }
         else if(this.best_node.x < map_x)
         {
            if(this.dir != LEFT)
            {
               this.dir = LEFT;
               this.angle = 180;
               this.state = TURNING;
               tile_id = LEFT_ID;
            }
         }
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
      
      public function kill(param1:Number) : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         NitromeGame.bonus.buddha.value = 0;
         var _loc2_:MovieClip = new BangBigMC();
         _loc2_.x = mc.x;
         _loc2_.y = mc.y;
         g.explosion_holder.addChild(_loc2_);
         g.addDebris(mc.x,mc.y,param1 > 0 ? 10 : -10,"FlyingGunDebris1","FlyingGunDebris2","FlyingGunDebris3");
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         var _loc2_:MovieClip = null;
         var _loc3_:int = 0;
         if(this.state == FIRING)
         {
            --this.health;
            _loc2_ = new HitSparkMC();
            _loc2_.x = param1.x >> 0;
            _loc2_.y = param1.y >> 0;
            _loc3_ = this.collision_rect.sideOf(param1.x,param1.y);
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
            }
         }
         else
         {
            this.shield.alpha = 1;
         }
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - 16;
         this.collision_rect.y = y - 16;
      }
   }
}

