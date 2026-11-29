package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1757")]
   public class NextLevelButton extends SimpleButton
   {
      
      public function NextLevelButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function doStuff() : void
      {
         NitromeGame.timeline.game.clearListeners();
         ++NitromeGame.selected_level;
         NitromeGame.timeline.popup_holder.hidePopUp();
         if(NitromeGame.selected_level == 11)
         {
            NitromeGame.timeline.game.clearAll();
            NitromeGame.timeline.game = null;
            NitromeGame.timeline.gotoAndStop("vignette");
         }
         else
         {
            NitromeGame.transition.doTween("game_reset");
         }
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

