package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1909")]
   public class GameHelpButton extends SimpleButton
   {
      
      public function GameHelpButton()
      {
         super();
         addFrameScript(0,this.frame1,9,this.frame10);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.timeline.game.pauseGame(true);
      }
      
      internal function frame10() : *
      {
         stop();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

