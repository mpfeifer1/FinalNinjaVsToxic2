package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1780")]
   public class ViewScoresButton extends SimpleButton
   {
      
      public function ViewScoresButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.transition.doTween("view_scores");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

