package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.MouseEvent;
   
   public class SimpleButton extends MovieClip
   {
      
      protected var over:Boolean = false;
      
      public var i:int;
      
      public function SimpleButton()
      {
         super();
         mouseChildren = false;
         buttonMode = true;
         addEventListener(MouseEvent.MOUSE_OVER,this.onMouseOver,false,0,true);
         addEventListener(MouseEvent.MOUSE_OUT,this.onMouseOut,false,0,true);
         addEventListener(MouseEvent.CLICK,this.onClick,false,0,true);
      }
      
      public function onClick(param1:MouseEvent) : void
      {
         stage.focus = stage;
      }
      
      protected function onMouseOut(param1:MouseEvent) : void
      {
         this.over = false;
         this.updateGraphic();
      }
      
      protected function onMouseOver(param1:MouseEvent) : void
      {
         this.over = true;
         this.updateGraphic();
      }
      
      protected function updateGraphic() : void
      {
         if(this.over)
         {
            gotoAndStop("_over");
         }
         else
         {
            gotoAndStop("_up");
         }
      }
   }
}

