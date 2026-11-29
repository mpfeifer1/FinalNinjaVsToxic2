package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1798")]
   public class ContinueGameButton extends SimpleButton
   {
      
      public function ContinueGameButton()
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

