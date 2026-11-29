package com.nitrome.engine_specific
{
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class RopeAnchor extends Star
   {
      
      public var can_rope:Boolean;
      
      public const SPEED:Number = 32;
      
      public var locked:Boolean;
      
      public var rope:Rope;
      
      public function RopeAnchor(param1:Number, param2:Number, param3:Number, param4:Number, param5:Sprite, param6:Game)
      {
         super(param1,param2,param3,param4,param5,param6);
         this.locked = false;
         this.can_rope = true;
         rope_star = true;
         this.rope = new Rope(this,param6.player);
      }
      
      public function convertToStar() : void
      {
         var _loc1_:Star = g.player.addStar(x,y,dx,dy);
         mc.parent.removeChild(mc);
         active = false;
         g.player.anchor = null;
         if(this.locked)
         {
            _loc1_.stick();
         }
      }
      
      public function pinTo(param1:Number, param2:Number) : void
      {
         this.x = ix = px = temp_x = param1;
         this.y = iy = py = temp_y = param2;
         this.locked = true;
      }
      
      override protected function anchor(param1:Block) : void
      {
         var _loc2_:Number = x - px;
         var _loc3_:Number = y - py;
         dy = 0;
         dx = 0;
         var _loc4_:Rect = new Rect(0,0,0,0);
         _loc4_.x = Math.min(x,px);
         _loc4_.y = Math.min(y,py);
         _loc4_.width = Math.abs(x - px);
         _loc4_.height = Math.abs(y - py);
         var _loc5_:* = _loc4_.intersection(param1);
         var _loc6_:Number = 0;
         var _loc7_:Number = 0;
         if(_loc2_ != 0)
         {
            _loc6_ = Math.min(Math.abs(_loc2_),_loc5_.width) * (_loc2_ > 0 ? 1 : -1);
         }
         if(_loc3_ != 0)
         {
            _loc7_ = Math.min(Math.abs(_loc3_),_loc5_.height) * (_loc3_ > 0 ? 1 : -1);
         }
         x -= _loc6_;
         y -= _loc7_;
         var _loc8_:int = param1.sideOf(x,y);
         if(param1.stacked & _loc8_)
         {
            if(_loc8_ == Rect.UP || _loc8_ == Rect.DOWN)
            {
               if(x < param1.x + param1.width * 0.5)
               {
                  --param1.x;
                  _loc8_ = Rect.LEFT;
                  if(param1.stacked & Rect.LEFT)
                  {
                     if(y < param1.y + param1.height * 0.5)
                     {
                        --param1.y;
                        _loc8_ = Rect.UP;
                     }
                     else
                     {
                        y = param1.y + param1.height;
                        _loc8_ = Rect.DOWN;
                     }
                  }
               }
               else
               {
                  x = param1.x + param1.width;
                  _loc8_ = Rect.RIGHT;
                  if(param1.stacked & Rect.RIGHT)
                  {
                     if(y < param1.y + param1.height * 0.5)
                     {
                        --param1.y;
                        _loc8_ = Rect.UP;
                     }
                     else
                     {
                        y = param1.y + param1.height;
                        _loc8_ = Rect.DOWN;
                     }
                  }
               }
            }
            else if(_loc8_ == Rect.RIGHT || _loc8_ == Rect.LEFT)
            {
               if(y < param1.y + param1.height * 0.5)
               {
                  --param1.y;
                  _loc8_ = Rect.UP;
                  if(param1.stacked & Rect.UP)
                  {
                     if(x < param1.x + param1.width * 0.5)
                     {
                        --param1.x;
                        _loc8_ = Rect.LEFT;
                     }
                     else
                     {
                        x = param1.x + param1.width;
                        _loc8_ = Rect.RIGHT;
                     }
                  }
               }
               else
               {
                  y = param1.y + param1.height;
                  _loc8_ = Rect.DOWN;
                  if(param1.stacked & Rect.DOWN)
                  {
                     if(x < param1.x + param1.width * 0.5)
                     {
                        --param1.x;
                        _loc8_ = Rect.LEFT;
                     }
                     else
                     {
                        x = param1.x + param1.width;
                        _loc8_ = Rect.RIGHT;
                     }
                  }
               }
            }
         }
         else if(_loc8_ == Rect.LEFT)
         {
            --param1.x;
         }
         else if(_loc8_ == Rect.UP)
         {
            --param1.y;
         }
         this.pinTo(x,y);
         this.rope.updateLine();
         if(!param1.attachable)
         {
            this.kill();
            g.player.hit();
            return;
         }
         if(param1.force_field)
         {
            this.kill();
            return;
         }
         if(g.mouse_pressed && RayCast.cast(this.rope,g.block_map) == null)
         {
            this.locked = true;
            g.player.createRope();
            var _loc9_:int = (mc as LiveStar).star.currentFrame;
            mc.parent.removeChild(mc);
            mc = new DeadStar();
            (mc as DeadStar).init(_loc9_);
            g.dead_star_holder.addChild(mc);
            this.updateMC();
            return;
         }
         this.kill();
      }
      
      override public function main() : void
      {
         if(active && !this.locked)
         {
            move();
            if(!g.scroller.contains(x,y))
            {
               this.kill();
               return;
            }
            encounterCollision();
            if(!active)
            {
               return;
            }
            blockCollision();
            this.updateMC();
            this.rope.updateLine();
            if(!this.locked && this.rope.len > 0 && RayCast.cast(this.rope,g.block_map) != null)
            {
               this.convertToStar();
               return;
            }
         }
      }
      
      override public function pin() : void
      {
         x = px = ix;
         y = px = iy;
      }
      
      override public function kill() : void
      {
         (mc as DeadStar).kill();
         active = false;
         g.player.anchor = null;
      }
      
      override public function updateMC() : void
      {
         mc.x = x >> 0;
         mc.y = y >> 0;
      }
   }
}

