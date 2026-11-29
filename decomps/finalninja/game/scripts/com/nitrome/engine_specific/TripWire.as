package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Trig;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class TripWire extends Encounter
   {
      
      private static const COLS:Array = [16384146,16318714,15532282];
      
      private static const ALPHA:Array = [0.45,0.25,0.15];
      
      public static const FIXED:int = 1;
      
      public static const TURNING:int = 2;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const WOBBLE_STEP:int = 6;
      
      public static const WARM_UP_STEP:Number = 0.02;
      
      public static var TURN_SPEED:int = 1;
      
      public var other_way:Boolean = false;
      
      public var strength:Number;
      
      public var dir:int;
      
      public var turn_step:int;
      
      public var turn_state:int;
      
      public var wobble:int;
      
      public var angle:int = 0;
      
      public var collision_rect:Rect;
      
      public var min_angle:int;
      
      private var i:int;
      
      public var max_angle:int;
      
      public var type:int;
      
      public var scan:Line;
      
      public var cast:RayCastReport;
      
      public function TripWire(param1:int, param2:int, param3:Sprite, param4:Game)
      {
         var _loc5_:Number = NaN;
         var _loc6_:Number = NaN;
         var _loc7_:Number = NaN;
         var _loc8_:Number = NaN;
         var _loc9_:Dot = null;
         var _loc10_:Number = NaN;
         var _loc11_:* = 0;
         var _loc12_:* = 0;
         super(param3,param4,false);
         this.type = param1;
         this.dir = param2;
         this.strength = 0;
         map_x = x * param4.SCALE >> 0;
         map_y = y * param4.SCALE >> 0;
         has_main = true;
         free = true;
         if(param1 == TURNING)
         {
            this.collision_rect = new Rect();
            _loc5_ = param4.scroller.width * param4.scale;
            _loc6_ = param4.scroller.height * param4.scale;
            _loc7_ = 0;
            _loc8_ = 0;
            if(param2 == UP)
            {
               _loc9_ = new Dot(32 + param4.scale * map_x,-1 + map_y * param4.scale);
               this.scan = new Line(_loc9_,new Dot(_loc9_.x,_loc9_.y - param4.scroller.width * param4.scroller.height * param4.scale));
               this.min_angle = 180;
               this.max_angle = 360;
            }
            else if(param2 == RIGHT)
            {
               _loc9_ = new Dot(param4.scale * (map_x + 1),32 + map_y * param4.scale);
               this.scan = new Line(_loc9_,new Dot(_loc9_.x + param4.scroller.width * param4.scroller.height * param4.scale,_loc9_.y));
               this.min_angle = 270;
               this.max_angle = 450;
            }
            else if(param2 == DOWN)
            {
               _loc9_ = new Dot(32 + param4.scale * map_x,(map_y + 1) * param4.scale);
               this.scan = new Line(_loc9_,new Dot(_loc9_.x,_loc9_.y + param4.scroller.width * param4.scroller.height * param4.scale));
               this.min_angle = 0;
               this.max_angle = 180;
            }
            else if(param2 == LEFT)
            {
               _loc9_ = new Dot(-1 + param4.scale * map_x,32 + map_y * param4.scale);
               this.scan = new Line(_loc9_,new Dot(_loc9_.x - param4.scroller.width * param4.scroller.height * param4.scale,_loc9_.y));
               this.min_angle = 90;
               this.max_angle = 270;
            }
            _loc10_ = -this.scan.len;
            this.i = 0;
            while(this.i < 178)
            {
               this.angle = (this.min_angle + this.i) % 360;
               this.rotate();
               this.cast = RayCast.initCast(this.scan,param4.block_map);
               if(this.cast != null)
               {
                  if(this.cast.ax < _loc5_)
                  {
                     _loc5_ = this.cast.ax;
                  }
                  if(this.cast.ay < _loc6_)
                  {
                     _loc6_ = this.cast.ay;
                  }
                  if(this.cast.ax > _loc7_)
                  {
                     _loc7_ = this.cast.ax;
                  }
                  if(this.cast.ay > _loc8_)
                  {
                     _loc8_ = this.cast.ay;
                  }
                  if(RayCast.dist > _loc10_)
                  {
                     _loc10_ = RayCast.dist;
                  }
               }
               ++this.i;
            }
            this.collision_rect.x = _loc5_;
            this.collision_rect.y = _loc6_;
            this.collision_rect.width = _loc7_ - _loc5_;
            this.collision_rect.height = _loc8_ - _loc6_;
            this.scan.len = _loc10_;
            this.getCurrentAngle();
         }
         else if(param1 == FIXED)
         {
            if(param2 == UP)
            {
               _loc11_ = map_x;
               _loc12_ = int(map_y - 1);
               while(_loc12_ > 0)
               {
                  if(param4.blocks_in_play[_loc12_][_loc11_] == param4.IN_PLAY)
                  {
                     break;
                  }
                  _loc12_--;
               }
               this.collision_rect = new Rect(30 + param4.scale * _loc11_,(_loc12_ + 1) * param4.scale,4,(map_y - 1 - _loc12_) * param4.scale);
               this.scan = new Line(new Dot(32 + param4.scale * map_x,map_y * param4.scale),new Dot(32 + param4.scale * map_x,(_loc12_ + 1) * param4.scale));
            }
            else if(param2 == RIGHT)
            {
               _loc12_ = map_y;
               _loc11_ = int(map_x + 1);
               while(_loc11_ < param4.scroller.width)
               {
                  if(param4.blocks_in_play[_loc12_][_loc11_] == param4.IN_PLAY)
                  {
                     break;
                  }
                  _loc11_++;
               }
               this.collision_rect = new Rect(param4.scale * (map_x + 1),30 + _loc12_ * param4.scale,(_loc11_ - 1 - map_x) * param4.scale,4);
               this.scan = new Line(new Dot(param4.scale * (map_x + 1),32 + map_y * param4.scale),new Dot(param4.scale * _loc11_,32 + map_y * param4.scale));
            }
            else if(param2 == DOWN)
            {
               _loc11_ = map_x;
               _loc12_ = int(map_y + 1);
               while(_loc12_ < param4.scroller.height)
               {
                  if(param4.blocks_in_play[_loc12_][_loc11_] == param4.IN_PLAY)
                  {
                     break;
                  }
                  _loc12_++;
               }
               this.collision_rect = new Rect(30 + param4.scale * _loc11_,(map_y + 1) * param4.scale,4,(_loc12_ - 1 - map_y) * param4.scale);
               this.scan = new Line(new Dot(32 + param4.scale * map_x,(map_y + 1) * param4.scale),new Dot(32 + param4.scale * _loc11_,_loc12_ * param4.scale));
            }
            else if(param2 == LEFT)
            {
               _loc12_ = map_y;
               _loc11_ = int(map_x - 1);
               while(_loc11_ > 0)
               {
                  if(param4.blocks_in_play[_loc12_][_loc11_] == param4.IN_PLAY)
                  {
                     break;
                  }
                  _loc11_--;
               }
               this.collision_rect = new Rect(param4.scale * (_loc11_ + 1),30 + _loc12_ * param4.scale,(map_x - 1 - _loc11_) * param4.scale,4);
               this.scan = new Line(new Dot(param4.scale * map_x,32 + map_y * param4.scale),new Dot(param4.scale * (_loc11_ + 1),32 + map_y * param4.scale));
            }
         }
         param4.addScanner(this);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(this.strength >= 1)
         {
            g.alert();
         }
      }
      
      public function getCurrentAngle() : void
      {
         this.angle = g.frame_count % 360;
         if(this.other_way)
         {
            this.angle = (this.angle + 180) % 360;
         }
         if(this.angle > 180)
         {
            this.turn_step = -TURN_SPEED;
            this.angle %= 180;
            this.angle = this.max_angle - this.angle;
         }
         else
         {
            this.turn_step = TURN_SPEED;
            this.angle += this.min_angle;
         }
      }
      
      public function rotate() : void
      {
         this.scan.dx = Trig.cos[this.angle % 360];
         this.scan.dy = Trig.sin[this.angle % 360];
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
         this.wobble = (this.wobble + WOBBLE_STEP) % 360;
         if(this.type == FIXED)
         {
            this.i = 1;
            while(this.i < 4)
            {
               g.scan_holder.graphics.lineStyle(this.i * 3,COLS[this.i - 1],this.strength * (ALPHA[this.i - 1] + Math.abs(Trig.sin[this.wobble] * 0.25)));
               g.scan_holder.graphics.moveTo(this.scan.a.x,this.scan.a.y);
               g.scan_holder.graphics.lineTo(this.scan.b.x,this.scan.b.y);
               ++this.i;
            }
         }
         else if(this.type == TURNING)
         {
            (mc as MovieClip).scanner.rotation = this.angle + 180;
            this.i = 1;
            while(this.i < 4)
            {
               g.scan_holder.graphics.lineStyle(this.i * 3,COLS[this.i - 1],this.strength * (ALPHA[this.i - 1] + Math.abs(Trig.sin[this.wobble] * 0.25)));
               g.scan_holder.graphics.moveTo(this.scan.a.x,this.scan.a.y);
               g.scan_holder.graphics.lineTo(this.cast.ax,this.cast.ay);
               ++this.i;
            }
         }
      }
      
      public function main() : void
      {
         if(this.type == TURNING)
         {
            if(this.turn_step > 0)
            {
               if(this.angle >= this.max_angle)
               {
                  this.angle = this.max_angle;
                  this.turn_step = -TURN_SPEED;
               }
            }
            else if(this.angle <= this.min_angle)
            {
               this.angle = this.min_angle;
               this.turn_step = TURN_SPEED;
            }
            this.angle += this.turn_step;
            this.rotate();
         }
         if(this.strength < 1 && g.alert_state == g.INACTIVE)
         {
            this.strength += WARM_UP_STEP;
         }
         else if(this.strength > 0 && g.alert_state == g.ACTIVE)
         {
            this.strength -= WARM_UP_STEP;
         }
         this.updateMC();
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         if(this.type == TURNING)
         {
            this.cast = RayCast.playerCast(this.scan,g.block_map,g.player);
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
         if(g.player.state == Player.STEALTH)
         {
            return false;
         }
         return this.collision_rect.intersects(param1);
      }
   }
}

