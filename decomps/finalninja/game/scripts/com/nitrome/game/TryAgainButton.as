package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1760")]
   public class TryAgainButton extends SimpleButton
   {
      
      public function TryAgainButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function doStuff() : void
      {
         NitromeGame.timeline.game.clearListeners();
         Score.value = 0;
         NitromeGame.level_score = 0;
         NitromeGame.timeline.popup_holder.hidePopUp();
         NitromeGame.transition.doTween("game_reset");
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         if(!NitromeGame.timeline.popup_holder.key_pressed)
         {
            this.doStuff();
         }
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

