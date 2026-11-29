package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import flash.display.Sprite;
   
   public class SpotBeam extends Encounter
   {
      
      public static const INACTIVE:int = 1;
      
      public static const ACTIVE:int = 2;
      
      public static const WARM_UP_STEP:Number = 0.2;
      
      public var state:int;
      
      public var fade:Boolean = false;
      
      public function SpotBeam(param1:Sprite, param2:Game)
      {
         super(param1,param2,true);
         has_collision = false;
         free = true;
         has_main = true;
         param1.alpha = 0;
         this.state = param2.alert_state;
         if(this.state == ACTIVE)
         {
            param1.alpha = 0;
         }
      }
      
      public function main() : void
      {
         if(!this.fade)
         {
            if(this.state == INACTIVE)
            {
               if(mc.alpha < 1)
               {
                  mc.alpha += WARM_UP_STEP;
               }
               else
               {
                  has_main = false;
               }
            }
            else if(this.state == ACTIVE)
            {
               if(mc.alpha > 0)
               {
                  mc.alpha -= WARM_UP_STEP;
               }
               else
               {
                  has_main = false;
               }
            }
         }
         else if(mc.alpha > 0)
         {
            mc.alpha -= 0.2;
         }
         else
         {
            active = false;
         }
      }
      
      override public function alert() : void
      {
         this.state = ACTIVE;
         has_main = true;
      }
      
      override public function standdown() : void
      {
         this.state = INACTIVE;
         has_main = true;
      }
   }
}

