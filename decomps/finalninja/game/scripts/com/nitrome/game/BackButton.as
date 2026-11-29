package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1794")]
   public class BackButton extends SimpleButton
   {
      
      public function BackButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.transition.doTween("title_screen");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

