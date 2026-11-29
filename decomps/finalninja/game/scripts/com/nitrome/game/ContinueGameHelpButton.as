package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1803")]
   public class ContinueGameHelpButton extends SimpleButton
   {
      
      public function ContinueGameHelpButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.timeline.game.pauseGame();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

