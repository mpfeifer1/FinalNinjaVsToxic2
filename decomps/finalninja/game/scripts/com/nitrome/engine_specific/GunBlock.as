package com.nitrome.engine_specific
{
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   
   public class GunBlock extends EncounterBlock
   {
      
      public static const FIRING_DELAY:int = 50;
      
      public static const FIRING_CHARGE_DELAY:int = 12;
      
      public var angle:int;
      
      public var mc_actual:Object;
      
      public var firing_count:int;
      
      public function GunBlock(param1:MovieClip, param2:Game)
      {
         super(param1,param2);
         has_main = true;
         this.firing_count = param2.frame_count % FIRING_DELAY;
      }
      
      public function setDirection(param1:int) : void
      {
         if(param1 == Rect.UP)
         {
            x = b.x + (g.scale >> 1);
            y = b.y - 15;
            this.angle = 270;
         }
         else if(param1 == Rect.RIGHT)
         {
            x = b.x + g.scale + 14;
            y = b.y + (g.scale >> 1);
            this.angle = 0;
         }
         else if(param1 == Rect.DOWN)
         {
            x = b.x + (g.scale >> 1);
            y = b.y + g.scale + 14;
            this.angle = 90;
         }
         else if(param1 == Rect.LEFT)
         {
            x = b.x - 15;
            y = b.y + (g.scale >> 1);
            this.angle = 180;
         }
      }
      
      public function main() : void
      {
         ++this.firing_count;
         if(this.firing_count == FIRING_DELAY - FIRING_CHARGE_DELAY)
         {
            (mc as MovieClip).gun.gotoAndPlay("fire");
         }
         if(this.firing_count >= FIRING_DELAY)
         {
            g.createBullet(x,y,this.angle);
            this.firing_count = 0;
         }
      }
      
      override public function unpause() : void
      {
         if((mc as MovieClip).gun.currentFrame < 3)
         {
            (mc as MovieClip).gun.stop();
         }
      }
   }
}

