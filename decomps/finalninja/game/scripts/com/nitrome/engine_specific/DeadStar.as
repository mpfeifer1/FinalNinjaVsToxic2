package com.nitrome.engine_specific
{
   import flash.display.Sprite;
   import flash.events.Event;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol321")]
   public class DeadStar extends Sprite
   {
      
      private static const FADE_RATE:Number = 0.2;
      
      public function DeadStar()
      {
         super();
      }
      
      public function init(param1:int) : void
      {
         if(param1 != 1)
         {
            if(param1 == 2)
            {
               rotation = 22.5;
            }
            else if(param1 == 3)
            {
               rotation = 45;
            }
            else if(param1 == 4)
            {
               rotation = 67.5;
            }
         }
      }
      
      private function main(param1:Event) : void
      {
         if(alpha > 0)
         {
            alpha -= FADE_RATE;
         }
         else
         {
            removeEventListener(Event.ENTER_FRAME,this.main);
            if(parent != null)
            {
               parent.removeChild(this);
            }
         }
      }
      
      public function kill() : void
      {
         addEventListener(Event.ENTER_FRAME,this.main,false,0,true);
      }
   }
}

