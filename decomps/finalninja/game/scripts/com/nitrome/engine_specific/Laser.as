package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   
   public class Laser extends Encounter
   {
      
      public const DELAY:int = 50;
      
      public const INACTIVE:int = 1;
      
      public const ACTIVE:int = 2;
      
      internal var count:int;
      
      internal var state:int;
      
      internal var timed:Boolean;
      
      internal var collision_rect:Rect;
      
      public const WARM_UP_STEP:Number = 0.2;
      
      public function Laser(param1:Boolean, param2:Rect, param3:MovieClip, param4:Game)
      {
         super(param3,param4,false);
         this.collision_rect = param2;
         this.timed = param1;
         this.state = this.ACTIVE;
         if(param1)
         {
            has_main = true;
            this.count = param4.frame_count % 100;
            if(this.count >= 50)
            {
               this.count %= 50;
               this.state = this.INACTIVE;
               param3.alpha = 0;
            }
         }
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         param1.hit();
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         if(this.state == this.ACTIVE)
         {
            return this.collision_rect.intersects(param1);
         }
         return false;
      }
      
      override public function debug() : void
      {
         this.collision_rect.draw(g.debug);
      }
      
      public function main() : void
      {
         ++this.count;
         if(this.state == this.ACTIVE)
         {
            if(this.count >= this.DELAY)
            {
               this.state = this.INACTIVE;
               this.count = 0;
            }
            if(mc.alpha < 1)
            {
               mc.alpha += this.WARM_UP_STEP;
            }
         }
         else if(this.state == this.INACTIVE)
         {
            if(this.count >= this.DELAY)
            {
               this.state = this.ACTIVE;
               this.count = 0;
            }
            if(mc.alpha > 0)
            {
               mc.alpha -= this.WARM_UP_STEP;
            }
         }
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.state == this.ACTIVE && this.collision_rect.contains(param1,param2);
      }
   }
}

