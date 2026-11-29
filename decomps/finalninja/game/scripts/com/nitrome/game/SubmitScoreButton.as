package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1763")]
   public class SubmitScoreButton extends SimpleButton
   {
      
      public function SubmitScoreButton()
      {
         super();
         addFrameScript(0,this.frame1);
         if(Score.value > NitromeGame.getLastSavedScore())
         {
            visible = true;
         }
         else
         {
            visible = false;
         }
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.timeline.game.clearListeners();
         NitromeGame.setLastSavedScore(Score.value);
         NitromeGame.timeline.popup_holder.hidePopUp();
         NitromeGame.transition.doTween("submit_score");
         NitromeGame.sound_manager.playMusic(SoundManager.MENU,false);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

