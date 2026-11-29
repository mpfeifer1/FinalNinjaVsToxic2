package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1769")]
   public class ContinueEndButton extends SimpleButton
   {
      
      public function ContinueEndButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function doStuff() : void
      {
         NitromeGame.timeline.game.clearListeners();
         NitromeGame.timeline.popup_holder.key_pressed = true;
         NitromeGame.transition.doTween("congrats");
         NitromeGame.sound_manager.crossFade(SoundManager.MENU);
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

