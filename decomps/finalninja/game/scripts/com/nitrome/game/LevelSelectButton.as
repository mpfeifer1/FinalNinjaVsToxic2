package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1754")]
   public class LevelSelectButton extends SimpleButton
   {
      
      public function LevelSelectButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.timeline.game.clearListeners();
         NitromeGame.transition.doTween("choose_level");
         NitromeGame.sound_manager.playMusic(SoundManager.MENU,false);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

