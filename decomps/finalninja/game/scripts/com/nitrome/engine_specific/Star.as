package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class Star extends Dot
   {
      
      public static const SPEED:Number = 32;
      
      public var active:Boolean;
      
      public var speed:Number = 32;
      
      public var px:Number;
      
      public var py:Number;
      
      public var temp_x:Number;
      
      public var dx:Number;
      
      public var map_x:int;
      
      public var map_y:int;
      
      public var samples:Array;
      
      public var dy:Number;
      
      public var dead:Boolean;
      
      public var mc:Sprite;
      
      public var temp_y:Number;
      
      public var g:Game;
      
      public var i:int;
      
      public var j:int;
      
      public var rope_star:Boolean = false;
      
      public function Star(param1:Number, param2:Number, param3:Number, param4:Number, param5:Sprite, param6:Game)
      {
         super(param1,param2);
         this.mc = param5;
         this.g = param6;
         this.dx = param3;
         this.dy = param4;
         this.px = ix = param1;
         this.py = iy = param2;
         this.samples = new Array();
         this.samples.push(new Dot(param1,param2));
         this.samples.push(new Dot(param1,param2));
         this.samples.push(new Dot(param1,param2));
         this.active = true;
         this.dead = false;
      }
      
      public function main() : void
      {
         if(this.active)
         {
            this.move();
            if(!this.g.scroller.contains(x,y))
            {
               this.erase();
            }
            if(this.active)
            {
               this.encounterCollision();
               this.blockCollision();
               this.updateMC();
            }
         }
      }
      
      protected function move() : void
      {
         this.px = x;
         this.py = y;
         var _loc1_:int = 0;
         while(_loc1_ < this.samples.length)
         {
            this.samples[_loc1_].x = x + this.dx * SPEED * 0.25 * (_loc1_ + 1);
            this.samples[_loc1_].y = y + this.dy * SPEED * 0.25 * (_loc1_ + 1);
            _loc1_++;
         }
         x += this.dx * SPEED;
         y += this.dy * SPEED;
      }
      
      protected function encounterCollision() : void
      {
         this.j = 0;
         while(this.j < this.samples.length)
         {
            this.i = 0;
            while(this.i < this.g.encounters.length)
            {
               if(this.g.encounters[this.i].has_collision)
               {
                  if(this.g.encounters[this.i].contains(this.samples[this.j].x,this.samples[this.j].y))
                  {
                     x = this.samples[this.j].x;
                     y = this.samples[this.j].y;
                     this.g.encounters[this.i].resolveWeaponCollision(this);
                     this.kill();
                     return;
                  }
               }
               ++this.i;
            }
            ++this.j;
         }
         this.i = 0;
         while(this.i < this.g.encounters.length)
         {
            if(this.g.encounters[this.i].has_collision)
            {
               if(this.g.encounters[this.i].contains(x,y))
               {
                  this.g.encounters[this.i].resolveWeaponCollision(this);
                  this.kill();
                  return;
               }
            }
            ++this.i;
         }
      }
      
      public function kill() : void
      {
         (this.mc as DeadStar).kill();
         this.active = false;
         this.dead = true;
      }
      
      public function stick() : void
      {
         this.active = false;
         var _loc1_:int = (this.mc as LiveStar).star.currentFrame;
         this.mc.parent.removeChild(this.mc);
         this.mc = new DeadStar();
         (this.mc as DeadStar).init(_loc1_);
         this.g.dead_star_holder.addChild(this.mc);
         this.updateMC();
      }
      
      public function erase() : void
      {
         this.mc.parent.removeChild(this.mc);
         this.active = false;
         this.dead = true;
      }
      
      public function updateMC() : void
      {
         this.mc.x = x >> 0;
         this.mc.y = y >> 0;
      }
      
      protected function blockCollision() : void
      {
         var _loc1_:int = 0;
         while(_loc1_ < this.samples.length)
         {
            this.map_x = this.samples[_loc1_].x * this.g.SCALE >> 0;
            this.map_y = this.samples[_loc1_].y * this.g.SCALE >> 0;
            if(isNaN(this.g.block_map[this.map_y][this.map_x]) && this.g.block_map[this.map_y][this.map_x] != null && Boolean(this.g.block_map[this.map_y][this.map_x].block))
            {
               x = this.samples[_loc1_].x;
               y = this.samples[_loc1_].y;
               this.anchor(this.g.block_map[this.map_y][this.map_x].b);
               if(this.rope_star)
               {
                  NitromeGame.sound_manager.playSound("star_hit");
               }
               return;
            }
            _loc1_++;
         }
         this.map_x = x * this.g.SCALE >> 0;
         this.map_y = y * this.g.SCALE >> 0;
         if(isNaN(this.g.block_map[this.map_y][this.map_x]) && this.g.block_map[this.map_y][this.map_x] != null && Boolean(this.g.block_map[this.map_y][this.map_x].block))
         {
            this.anchor(this.g.block_map[this.map_y][this.map_x].b);
            if(this.rope_star)
            {
               NitromeGame.sound_manager.playSound("star_hit");
            }
         }
      }
      
      protected function anchor(param1:Block) : void
      {
         var _loc2_:Number = x - this.px;
         var _loc3_:Number = y - this.py;
         var _loc4_:Rect = new Rect(0,0,0,0);
         _loc4_.x = Math.min(x,this.px);
         _loc4_.y = Math.min(y,this.py);
         _loc4_.width = Math.abs(x - this.px);
         _loc4_.height = Math.abs(y - this.py);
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
               }
               else
               {
                  x = param1.x + param1.width;
                  _loc8_ = Rect.RIGHT;
               }
            }
            else if(_loc8_ == Rect.RIGHT || _loc8_ == Rect.LEFT)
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
         else if(_loc8_ == Rect.LEFT)
         {
            --param1.x;
         }
         else if(_loc8_ == Rect.UP)
         {
            --param1.y;
         }
         this.active = false;
         var _loc9_:int = (this.mc as LiveStar).star.currentFrame;
         this.mc.parent.removeChild(this.mc);
         this.mc = new DeadStar();
         (this.mc as DeadStar).init(_loc9_);
         this.g.dead_star_holder.addChild(this.mc);
         this.updateMC();
         if(param1.force_field)
         {
            this.kill();
         }
      }
   }
}

