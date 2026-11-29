package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   
   public class Bullet extends Encounter
   {
      
      public static const SPEED:Number = 8;
      
      public var px:Number;
      
      public var py:Number;
      
      public var temp_x:Number;
      
      public var temp_y:Number;
      
      public function Bullet(param1:Number, param2:Number, param3:MovieClip, param4:Game)
      {
         super(param3,param4,true);
         has_main = true;
         kill_on_collision = true;
         this.px = x - param1 * SPEED;
         this.py = y - param2 * SPEED;
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         param1.hit();
         this.kill();
      }
      
      public function erase() : void
      {
         active = false;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return param1.intersectsCircle(x,y,3);
      }
      
      public function main() : void
      {
         var _loc1_:Block = null;
         var _loc2_:int = 0;
         var _loc3_:Number = NaN;
         var _loc4_:Number = NaN;
         var _loc5_:Rect = null;
         var _loc6_:* = undefined;
         var _loc7_:Number = NaN;
         var _loc8_:Number = NaN;
         this.temp_x = x;
         this.temp_y = y;
         x += x - this.px;
         y += y - this.py;
         this.px = this.temp_x;
         this.py = this.temp_y;
         map_x = x * g.SCALE >> 0;
         map_y = y * g.SCALE >> 0;
         this.updateMC();
         if(!g.scroller.contains(x,y))
         {
            this.erase();
            return;
         }
         if(isNaN(g.block_map[map_y][map_x]) && g.block_map[map_y][map_x] != null && Boolean(g.block_map[map_y][map_x].block))
         {
            _loc1_ = g.block_map[map_y][map_x].b;
            _loc2_ = _loc1_.sideOf(x,y);
            _loc3_ = x - this.px;
            _loc4_ = y - this.py;
            _loc5_ = new Rect(0,0,0,0);
            _loc5_.x = Math.min(x,this.px);
            _loc5_.y = Math.min(y,this.py);
            _loc5_.width = Math.abs(x - this.px);
            _loc5_.height = Math.abs(y - this.py);
            _loc6_ = _loc5_.intersection(_loc1_);
            _loc7_ = 0;
            _loc8_ = 0;
            if(_loc3_ != 0)
            {
               _loc7_ = Math.min(Math.abs(_loc3_),_loc6_.width) * (_loc3_ > 0 ? 1 : -1);
            }
            if(_loc4_ != 0)
            {
               _loc8_ = Math.min(Math.abs(_loc4_),_loc6_.height) * (_loc4_ > 0 ? 1 : -1);
            }
            x -= _loc7_;
            y -= _loc8_;
            _loc2_ = _loc1_.sideOf(x,y);
            if(_loc1_.stacked & _loc2_)
            {
               if(_loc2_ == Rect.UP || _loc2_ == Rect.DOWN)
               {
                  if(x < _loc1_.x + _loc1_.width * 0.5)
                  {
                     --_loc1_.x;
                     _loc2_ = Rect.LEFT;
                  }
                  else
                  {
                     x = _loc1_.x + _loc1_.width;
                     _loc2_ = Rect.RIGHT;
                  }
               }
               else if(_loc2_ == Rect.RIGHT || _loc2_ == Rect.LEFT)
               {
                  if(y < _loc1_.y + _loc1_.height * 0.5)
                  {
                     --_loc1_.y;
                     _loc2_ = Rect.UP;
                  }
                  else
                  {
                     y = _loc1_.y + _loc1_.height;
                     _loc2_ = Rect.DOWN;
                  }
               }
            }
            else if(_loc2_ == Rect.LEFT)
            {
               --_loc1_.x;
            }
            else if(_loc2_ == Rect.UP)
            {
               --_loc1_.y;
            }
            this.updateMC();
            this.kill();
         }
      }
      
      public function setDirection(param1:Number, param2:Number) : void
      {
      }
      
      public function kill() : void
      {
         if(!active)
         {
            return;
         }
         active = false;
         var _loc1_:MovieClip = new BulletHitMC();
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.effect_holder.addChild(_loc1_);
      }
      
      public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
   }
}

